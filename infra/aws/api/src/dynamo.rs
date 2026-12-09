//! Almacén en DynamoDB. Una sola tabla (`pk`, `sk`); diseño en el plan 1, Tarea 6.
use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use aws_sdk_dynamodb::Client;
use aws_sdk_dynamodb::error::DisplayErrorContext;
use aws_sdk_dynamodb::operation::transact_write_items::TransactWriteItemsError;
use aws_sdk_dynamodb::primitives::Blob;
use aws_sdk_dynamodb::types::{AttributeValue as V, DeleteRequest, Put, PutRequest, TransactWriteItem, Update, WriteRequest};

use crate::error::ErrorApi;
use crate::estado::Almacen;
use crate::familia::{Alta, Familia};

type R<T> = Result<T, ErrorApi>;
type Item = HashMap<String, V>;

/// La familia se guarda 90 días después del fin de la suscripción.
const TTL_FAMILIA: u64 = 90 * 86_400;
/// Los contadores de cuota viven dos días.
const TTL_CUOTA: u64 = 172_800;
/// Reintentos ante conflictos de transacción o altas que cambian entre la lectura y la escritura.
const INTENTOS: u32 = 8;

pub struct AlmacenDynamo {
    cliente: Client,
    tabla: String,
}

fn err(e: impl std::error::Error) -> ErrorApi {
    ErrorApi::Interno(format!("dynamo: {}", DisplayErrorContext(e)))
}

fn s(x: impl Into<String>) -> V {
    V::S(x.into())
}

fn n(x: u64) -> V {
    V::N(x.to_string())
}

fn clave(pk: impl Into<String>, sk: impl Into<String>) -> Item {
    HashMap::from([("pk".into(), s(pk)), ("sk".into(), s(sk))])
}

fn ahora() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn texto<'a>(it: &'a Item, k: &str) -> R<&'a str> {
    it.get(k).and_then(|v| v.as_s().ok()).map(String::as_str).ok_or_else(|| ErrorApi::Interno(format!("dynamo: falta {k}")))
}

fn numero(it: &Item, k: &str) -> R<u64> {
    let v = it.get(k).and_then(|v| v.as_n().ok()).and_then(|x| x.parse().ok());
    v.ok_or_else(|| ErrorApi::Interno(format!("dynamo: falta {k}")))
}

fn bytes(it: &Item, k: &str) -> R<Vec<u8>> {
    let v = it.get(k).and_then(|v| v.as_b().ok()).map(|b| b.as_ref().to_vec());
    v.ok_or_else(|| ErrorApi::Interno(format!("dynamo: falta {k}")))
}

fn item_familia(f: &Familia) -> Item {
    let mut it = clave(format!("F#{}", f.fid), "META");
    it.insert("wh".into(), V::B(Blob::new(f.wh)));
    it.insert("tok".into(), s(&f.token));
    it.insert("hasta".into(), n(f.hasta));
    it.insert("fin".into(), n(f.fin));
    it.insert("ttl".into(), n(f.fin + TTL_FAMILIA));
    it
}

impl AlmacenDynamo {
    pub fn nuevo(cliente: Client, tabla: impl Into<String>) -> Self {
        Self { cliente, tabla: tabla.into() }
    }

    async fn leer(&self, pk: String, sk: &str) -> R<Option<Item>> {
        let r = self.cliente.get_item().table_name(&self.tabla).set_key(Some(clave(pk, sk))).consistent_read(true).send().await;
        Ok(r.map_err(err)?.item)
    }

    /// Escribe en lotes de 25 y reintenta lo que DynamoDB deja sin procesar.
    async fn lotes(&self, mut pendientes: Vec<WriteRequest>) -> R<()> {
        let mut intento = 0;
        while !pendientes.is_empty() {
            let resto = pendientes.split_off(pendientes.len().min(25));
            let lote = std::mem::replace(&mut pendientes, resto);
            let r = self.cliente.batch_write_item().request_items(&self.tabla, lote).send().await.map_err(err)?;
            let sin_procesar = r.unprocessed_items.and_then(|mut m| m.remove(&self.tabla)).unwrap_or_default();
            if !sin_procesar.is_empty() {
                intento += 1;
                if intento > INTENTOS {
                    return Err(ErrorApi::Interno("dynamo: lote sin procesar".into()));
                }
                tokio::time::sleep(Duration::from_millis(20 * u64::from(intento))).await;
                pendientes.extend(sin_procesar);
            }
        }
        Ok(())
    }
}

impl Almacen for AlmacenDynamo {
    async fn familia(&self, fid: &str) -> R<Option<Familia>> {
        let Some(it) = self.leer(format!("F#{fid}"), "META").await? else { return Ok(None) };
        let wh: [u8; 32] = bytes(&it, "wh")?.try_into().map_err(|_| ErrorApi::Interno("dynamo: wh".into()))?;
        let (token, hasta, fin) = (texto(&it, "tok")?.to_string(), numero(&it, "hasta")?, numero(&it, "fin")?);
        Ok(Some(Familia { fid: fid.into(), wh, token, hasta, fin }))
    }

    /// Lee la familia y escribe ligadura y familia en una transacción condicionada a lo leído;
    /// si otra alta cambia algo entre medias, la transacción se cancela y se vuelve a empezar.
    async fn alta(&self, f: &Familia, token_hash: &str, max: usize) -> R<Alta> {
        for intento in 0..INTENTOS {
            let previa = self.familia(&f.fid).await?;
            if previa.as_ref().is_some_and(|p| p.wh != f.wh) {
                return Ok(Alta::OtroWh);
            }
            let ligar = Update::builder()
                .table_name(&self.tabla)
                .set_key(Some(clave(format!("T#{token_hash}"), "META")))
                .update_expression("ADD #fids :f")
                .condition_expression("attribute_not_exists(#fids) OR size(#fids) < :max OR contains(#fids, :fid)")
                .expression_attribute_names("#fids", "fids")
                .expression_attribute_values(":f", V::Ss(vec![f.fid.clone()]))
                .expression_attribute_values(":fid", s(&f.fid))
                .expression_attribute_values(":max", n(max as u64))
                .build()
                .map_err(err)?;
            let guardar = Put::builder().table_name(&self.tabla).set_item(Some(item_familia(f)));
            let guardar = match &previa {
                None => guardar.condition_expression("attribute_not_exists(pk)"),
                Some(_) => guardar
                    .condition_expression("#wh = :wh")
                    .expression_attribute_names("#wh", "wh")
                    .expression_attribute_values(":wh", V::B(Blob::new(f.wh))),
            }
            .build()
            .map_err(err)?;
            let r = self
                .cliente
                .transact_write_items()
                .transact_items(TransactWriteItem::builder().update(ligar).build())
                .transact_items(TransactWriteItem::builder().put(guardar).build())
                .send()
                .await;
            let e = match r {
                Ok(_) => return Ok(if previa.is_some() { Alta::YaExistia } else { Alta::Nueva }),
                Err(e) => e,
            };
            let Some(TransactWriteItemsError::TransactionCanceledException(c)) = e.as_service_error() else { return Err(err(e)) };
            let fallo = |i: usize| c.cancellation_reasons().get(i).and_then(|x| x.code()) == Some("ConditionalCheckFailed");
            if fallo(0) && !fallo(1) {
                return Ok(Alta::Llena);
            }
            // La familia cambió desde la lectura o hubo un conflicto con otra transacción.
            tokio::time::sleep(Duration::from_millis(10 * u64::from(intento + 1))).await;
        }
        Err(ErrorApi::Interno("dynamo: alta sin acuerdo".into()))
    }

    async fn vigencia(&self, fid: &str, hasta: u64, fin: u64) -> R<()> {
        let r = self
            .cliente
            .update_item()
            .table_name(&self.tabla)
            .set_key(Some(clave(format!("F#{fid}"), "META")))
            .update_expression("SET #hasta = :h, #fin = :f, #ttl = :t")
            .condition_expression("attribute_exists(pk)")
            .expression_attribute_names("#hasta", "hasta")
            .expression_attribute_names("#fin", "fin")
            .expression_attribute_names("#ttl", "ttl")
            .expression_attribute_values(":h", n(hasta))
            .expression_attribute_values(":f", n(fin))
            .expression_attribute_values(":t", n(fin + TTL_FAMILIA))
            .send()
            .await;
        match r {
            Err(e) if !e.as_service_error().is_some_and(|x| x.is_conditional_check_failed_exception()) => Err(err(e)),
            _ => Ok(()),
        }
    }

    async fn consumir_cuota(&self, fid: &str, ruta: &str, dia: &str, tope: u32) -> R<bool> {
        let r = self
            .cliente
            .update_item()
            .table_name(&self.tabla)
            .set_key(Some(clave(format!("F#{fid}"), format!("Q#{dia}#{ruta}"))))
            .update_expression("ADD #n :uno SET #ttl = :t")
            .condition_expression("attribute_not_exists(#n) OR #n < :tope")
            .expression_attribute_names("#n", "n")
            .expression_attribute_names("#ttl", "ttl")
            .expression_attribute_values(":uno", n(1))
            .expression_attribute_values(":tope", n(u64::from(tope)))
            .expression_attribute_values(":t", n(ahora() + TTL_CUOTA))
            .send()
            .await;
        match r {
            Ok(_) => Ok(true),
            Err(e) if e.as_service_error().is_some_and(|x| x.is_conditional_check_failed_exception()) => Ok(false),
            Err(e) => Err(err(e)),
        }
    }

    async fn guardar_dias(&self, fid: &str, dias: &[(String, Vec<u8>)], ttl: u64) -> R<()> {
        let mut escrituras = Vec::with_capacity(dias.len());
        for (d, b) in dias {
            let mut it = clave(format!("F#{fid}"), format!("D#{d}"));
            it.insert("b".into(), V::B(Blob::new(b.clone())));
            it.insert("ttl".into(), n(ttl));
            escrituras.push(WriteRequest::builder().put_request(PutRequest::builder().set_item(Some(it)).build().map_err(err)?).build());
        }
        self.lotes(escrituras).await
    }

    // Sin paginar: 62 bloques de 4 096 bytes como máximo caben en una página de 1 MB.
    async fn leer_dias(&self, fid: &str, desde: &str, max: usize) -> R<Vec<(String, Vec<u8>)>> {
        let r = self
            .cliente
            .query()
            .table_name(&self.tabla)
            .key_condition_expression("pk = :p AND sk BETWEEN :desde AND :fin")
            .expression_attribute_values(":p", s(format!("F#{fid}")))
            .expression_attribute_values(":desde", s(format!("D#{desde}")))
            .expression_attribute_values(":fin", s("D#9999"))
            .limit(i32::try_from(max).unwrap_or(i32::MAX))
            .consistent_read(true)
            .send()
            .await
            .map_err(err)?;
        let dia = |it: &Item| Ok((texto(it, "sk")?.trim_start_matches("D#").to_string(), bytes(it, "b")?));
        r.items().iter().map(dia).collect()
    }

    async fn guardar_respaldo(&self, fid: &str, b: &[u8], ttl: u64) -> R<()> {
        let mut it = clave(format!("F#{fid}"), "R");
        it.insert("b".into(), V::B(Blob::new(b)));
        it.insert("ttl".into(), n(ttl));
        self.cliente.put_item().table_name(&self.tabla).set_item(Some(it)).send().await.map_err(err)?;
        Ok(())
    }

    async fn leer_respaldo(&self, fid: &str) -> R<Option<Vec<u8>>> {
        self.leer(format!("F#{fid}"), "R").await?.map(|it| bytes(&it, "b")).transpose()
    }

    async fn borrar_familia(&self, fid: &str, token_hash: &str) -> R<()> {
        let mut borrar = Vec::new();
        let mut desde: Option<Item> = None;
        loop {
            let r = self
                .cliente
                .query()
                .table_name(&self.tabla)
                .key_condition_expression("pk = :p")
                .projection_expression("pk, sk")
                .expression_attribute_values(":p", s(format!("F#{fid}")))
                .set_exclusive_start_key(desde)
                .consistent_read(true)
                .send()
                .await
                .map_err(err)?;
            for it in r.items() {
                // Las cuotas se quedan hasta su TTL: borrar y reactivar no debe reiniciarlas.
                if !texto(it, "sk")?.starts_with("Q#") {
                    let k = DeleteRequest::builder().set_key(Some(it.clone())).build().map_err(err)?;
                    borrar.push(WriteRequest::builder().delete_request(k).build());
                }
            }
            desde = r.last_evaluated_key().cloned();
            if desde.is_none() {
                break;
            }
        }
        self.lotes(borrar).await?;
        let r = self
            .cliente
            .update_item()
            .table_name(&self.tabla)
            .set_key(Some(clave(format!("T#{token_hash}"), "META")))
            .update_expression("DELETE #fids :f")
            .condition_expression("attribute_exists(pk)")
            .expression_attribute_names("#fids", "fids")
            .expression_attribute_values(":f", V::Ss(vec![fid.into()]))
            .send()
            .await;
        match r {
            Err(e) if !e.as_service_error().is_some_and(|x| x.is_conditional_check_failed_exception()) => Err(err(e)),
            _ => Ok(()),
        }
    }

    async fn sumar_contadores(&self, semana: &str, pares: &[(String, String)]) -> R<()> {
        for (f, t) in pares {
            self.cliente
                .update_item()
                .table_name(&self.tabla)
                .set_key(Some(clave(format!("C#{semana}"), format!("{f}#{t}"))))
                .update_expression("ADD #n :uno")
                .expression_attribute_names("#n", "n")
                .expression_attribute_values(":uno", n(1))
                .send()
                .await
                .map_err(err)?;
        }
        Ok(())
    }

    async fn usar_token(&self, hash_token: &str, ttl: u64) -> R<bool> {
        let mut it = clave(format!("U#{hash_token}"), "META");
        it.insert("ttl".into(), n(ttl));
        let r = self.cliente.put_item().table_name(&self.tabla).set_item(Some(it)).condition_expression("attribute_not_exists(pk)").send().await;
        match r {
            Ok(_) => Ok(true),
            Err(e) if e.as_service_error().is_some_and(|x| x.is_conditional_check_failed_exception()) => Ok(false),
            Err(e) => Err(err(e)),
        }
    }
}
