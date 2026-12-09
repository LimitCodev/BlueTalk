//! `AlmacenDynamo` contra AWS Emulator local. No corren en `cargo test` normal:
//! `aws-emu env SSL_CERT_FILE=$HOME/.aws/emulator/9297/ca.pem cargo test --test dynamo_emu -- --include-ignored`
//! (o el mismo comando detrás de `aws-emu medir`). Cada prueba crea su propia tabla. Solo datos sintéticos.
mod comun;

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use aws_sdk_dynamodb::Client;
use aws_sdk_dynamodb::types::{
    AttributeDefinition, AttributeValue, BillingMode, KeySchemaElement, KeyType, ScalarAttributeType, TimeToLiveSpecification,
};
use bluetalk_api::dynamo::AlmacenDynamo;
use bluetalk_api::estado::Almacen;
use bluetalk_api::familia::{Alta, Familia};
use comun::{AHORA, FIN, hex_sha};

static N: AtomicU32 = AtomicU32::new(0);

fn ahora_real() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
}

/// Cliente del emulador y tabla nueva con el diseño de la plantilla.
/// La tabla va en `(cliente, nombre)` para leer ítems crudos.
async fn tabla() -> ((Client, String), AlmacenDynamo) {
    // Barrera: nunca contra AWS real.
    let endpoint = std::env::var("AWS_ENDPOINT_URL").unwrap_or_default();
    assert!(std::env::var("AWS_EMULATOR").as_deref() == Ok("1") && endpoint.starts_with("https://127.0.0.1:"), "ejecutar con aws-emu");
    let cfg = aws_config::load_defaults(aws_config::BehaviorVersion::latest()).await;
    let c = Client::new(&cfg);
    let nombre = format!("bluetalk-t6-{}-{}", ahora_real(), N.fetch_add(1, Ordering::SeqCst));
    let clave = |n: &str, t| KeySchemaElement::builder().attribute_name(n).key_type(t).build().unwrap();
    let atributo = |n: &str| AttributeDefinition::builder().attribute_name(n).attribute_type(ScalarAttributeType::S).build().unwrap();
    c.create_table()
        .table_name(&nombre)
        .billing_mode(BillingMode::PayPerRequest)
        .key_schema(clave("pk", KeyType::Hash))
        .key_schema(clave("sk", KeyType::Range))
        .attribute_definitions(atributo("pk"))
        .attribute_definitions(atributo("sk"))
        .send()
        .await
        .unwrap();
    // Como en AWS real, la tabla nace en CREATING y no admite cambios hasta estar ACTIVE.
    for _ in 0..100 {
        let d = c.describe_table().table_name(&nombre).send().await.unwrap();
        if d.table.and_then(|t| t.table_status) == Some(aws_sdk_dynamodb::types::TableStatus::Active) {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    c.update_time_to_live()
        .table_name(&nombre)
        .time_to_live_specification(TimeToLiveSpecification::builder().attribute_name("ttl").enabled(true).build().unwrap())
        .send()
        .await
        .unwrap();
    ((c.clone(), nombre.clone()), AlmacenDynamo::nuevo(c, nombre))
}

fn fid(n: u8) -> String {
    format!("{}{}", "q".repeat(25), (b'a' + n) as char)
}

fn familia(fid: &str, wh: u8, token: &str) -> Familia {
    Familia { fid: fid.into(), wh: [wh; 32], token: token.into(), hasta: AHORA + 86_400, fin: FIN }
}

fn th(token: &str) -> String {
    hex_sha(token.as_bytes())
}

async fn item((c, t): &(Client, String), pk: &str, sk: &str) -> Option<std::collections::HashMap<String, AttributeValue>> {
    let r = c.get_item().table_name(t).key("pk", AttributeValue::S(pk.into())).key("sk", AttributeValue::S(sk.into())).send().await.unwrap();
    r.item
}

fn num(it: &std::collections::HashMap<String, AttributeValue>, k: &str) -> u64 {
    it[k].as_n().unwrap().parse().unwrap()
}

#[tokio::test]
#[ignore = "requiere aws-emu"]
async fn alta_nueva_ya_existia_otro_wh_y_llena() {
    let (c, a) = tabla().await;
    let f = familia(&fid(0), 1, "compra-1");
    assert_eq!(a.alta(&f, &th("compra-1"), 3).await.unwrap(), Alta::Nueva);
    assert_eq!(a.alta(&f, &th("compra-1"), 3).await.unwrap(), Alta::YaExistia);

    // Mismo wh, otra compra: actualiza token, hasta y fin, y la liga al token nuevo.
    let renovada = Familia { token: "compra-2".into(), hasta: AHORA + 100, fin: FIN + 1_000, ..f.clone() };
    assert_eq!(a.alta(&renovada, &th("compra-2"), 3).await.unwrap(), Alta::YaExistia);
    let leida = a.familia(&f.fid).await.unwrap().unwrap();
    assert_eq!((leida.wh, leida.token.as_str(), leida.hasta, leida.fin), ([1; 32], "compra-2", AHORA + 100, FIN + 1_000));
    let meta = item(&c, &format!("F#{}", f.fid), "META").await.unwrap();
    assert_eq!(num(&meta, "ttl"), FIN + 1_000 + 90 * 86_400);

    // Otro wh: no toca nada.
    assert_eq!(a.alta(&familia(&f.fid, 9, "compra-9"), &th("compra-9"), 3).await.unwrap(), Alta::OtroWh);
    assert_eq!(a.familia(&f.fid).await.unwrap().unwrap().token, "compra-2");
    assert!(item(&c, &format!("T#{}", th("compra-9")), "META").await.is_none());

    // compra-2 ya liga fid(0): caben dos más y el cuarto da Llena sin guardarse.
    assert_eq!(a.alta(&familia(&fid(1), 1, "compra-2"), &th("compra-2"), 3).await.unwrap(), Alta::Nueva);
    assert_eq!(a.alta(&familia(&fid(2), 1, "compra-2"), &th("compra-2"), 3).await.unwrap(), Alta::Nueva);
    assert_eq!(a.alta(&familia(&fid(3), 1, "compra-2"), &th("compra-2"), 3).await.unwrap(), Alta::Llena);
    assert!(a.familia(&fid(3)).await.unwrap().is_none());
    // Un fid ya ligado sigue entrando aunque el token esté lleno.
    assert_eq!(a.alta(&familia(&fid(1), 1, "compra-2"), &th("compra-2"), 3).await.unwrap(), Alta::YaExistia);
    assert!(a.familia("zzzzzzzzzzzzzzzzzzzzzzzzzz").await.unwrap().is_none());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requiere aws-emu"]
async fn cuatro_altas_concurrentes_dejan_3_fids() {
    let (c, a) = tabla().await;
    let a = Arc::new(a);
    let tareas: Vec<_> = (0..4)
        .map(|n| {
            let a = a.clone();
            tokio::spawn(async move { a.alta(&familia(&fid(n), 1, "compra-c"), &th("compra-c"), 3).await.unwrap() })
        })
        .collect();
    let mut altas = Vec::new();
    for t in tareas {
        altas.push(t.await.unwrap());
    }
    assert_eq!(altas.iter().filter(|x| **x == Alta::Nueva).count(), 3, "{altas:?}");
    assert_eq!(altas.iter().filter(|x| **x == Alta::Llena).count(), 1, "{altas:?}");
    let lig = item(&c, &format!("T#{}", th("compra-c")), "META").await.unwrap();
    assert_eq!(lig["fids"].as_ss().unwrap().len(), 3);
}

#[tokio::test]
#[ignore = "requiere aws-emu"]
async fn vigencia_actualiza_y_no_crea_familias() {
    let (c, a) = tabla().await;
    let f = familia(&fid(0), 1, "compra-1");
    a.alta(&f, &th("compra-1"), 3).await.unwrap();
    a.vigencia(&f.fid, AHORA + 5, FIN + 7).await.unwrap();
    let leida = a.familia(&f.fid).await.unwrap().unwrap();
    assert_eq!((leida.hasta, leida.fin), (AHORA + 5, FIN + 7));
    assert_eq!(num(&item(&c, &format!("F#{}", f.fid), "META").await.unwrap(), "ttl"), FIN + 7 + 90 * 86_400);
    a.vigencia(&fid(5), 1, 2).await.unwrap();
    assert!(item(&c, &format!("F#{}", fid(5)), "META").await.is_none());
}

#[tokio::test]
#[ignore = "requiere aws-emu"]
async fn cuota_se_agota_en_el_tope_por_ruta_y_dia() {
    let (c, a) = tabla().await;
    let f = fid(0);
    for _ in 0..4 {
        assert!(a.consumir_cuota(&f, "respaldo_put", "2026-11-26", 4).await.unwrap());
    }
    assert!(!a.consumir_cuota(&f, "respaldo_put", "2026-11-26", 4).await.unwrap());
    assert!(a.consumir_cuota(&f, "respaldo_get", "2026-11-26", 4).await.unwrap());
    assert!(a.consumir_cuota(&f, "respaldo_put", "2026-11-27", 4).await.unwrap());
    let q = item(&c, &format!("F#{f}"), "Q#2026-11-26#respaldo_put").await.unwrap();
    assert_eq!(num(&q, "n"), 4);
    let ttl = num(&q, "ttl");
    assert!(ttl.abs_diff(ahora_real() + 172_800) < 120, "{ttl}");
}

#[tokio::test]
#[ignore = "requiere aws-emu"]
async fn dias_se_sobrescriben_y_se_leen_en_orden_con_tope() {
    let (c, a) = tabla().await;
    let f = fid(0);
    let dias = |v: &[(&str, &[u8])]| v.iter().map(|(d, b)| (d.to_string(), b.to_vec())).collect::<Vec<_>>();
    a.guardar_dias(&f, &dias(&[("2026-11-26", b"tres"), ("2026-11-24", b"uno"), ("2026-11-25", b"dos")]), 123).await.unwrap();
    a.guardar_dias(&f, &dias(&[("2026-11-25", b"DOS")]), 456).await.unwrap();
    a.guardar_dias(&fid(1), &dias(&[("2026-11-25", b"ajeno")]), 456).await.unwrap();
    a.consumir_cuota(&f, "dias_put", "2026-11-26", 10).await.unwrap();
    a.guardar_respaldo(&f, b"copia", 9).await.unwrap();
    assert_eq!(a.leer_dias(&f, "2026-11-25", 62).await.unwrap(), dias(&[("2026-11-25", b"DOS"), ("2026-11-26", b"tres")]));
    assert_eq!(a.leer_dias(&f, "2026-01-01", 2).await.unwrap(), dias(&[("2026-11-24", b"uno"), ("2026-11-25", b"DOS")]));
    assert!(a.leer_dias(&f, "2026-11-27", 62).await.unwrap().is_empty());
    assert_eq!(num(&item(&c, &format!("F#{f}"), "D#2026-11-25").await.unwrap(), "ttl"), 456);

    // 70 días: GET devuelve 62 como máximo.
    let muchos: Vec<_> = (0..70u64).map(|n| (bluetalk_api::fecha::dia_civil(AHORA - n * 86_400), vec![n as u8; 4096])).collect();
    for trozo in muchos.chunks(7) {
        a.guardar_dias(&fid(2), trozo, 1).await.unwrap();
    }
    let leidos = a.leer_dias(&fid(2), "2026-01-01", 62).await.unwrap();
    assert_eq!(leidos.len(), 62);
    assert!(leidos.windows(2).all(|w| w[0].0 < w[1].0));
}

#[tokio::test]
#[ignore = "requiere aws-emu"]
async fn respaldo_se_guarda_sobrescribe_y_lee() {
    let (c, a) = tabla().await;
    let f = fid(0);
    assert!(a.leer_respaldo(&f).await.unwrap().is_none());
    a.guardar_respaldo(&f, b"primera", 10).await.unwrap();
    let grande: Vec<u8> = (0..262_144u32).map(|i| (i % 251) as u8).collect();
    a.guardar_respaldo(&f, &grande, 20).await.unwrap();
    assert_eq!(a.leer_respaldo(&f).await.unwrap().unwrap(), grande);
    assert_eq!(num(&item(&c, &format!("F#{f}"), "R").await.unwrap(), "ttl"), 20);
}

#[tokio::test]
#[ignore = "requiere aws-emu"]
async fn borrar_familia_conserva_cuotas_libera_cupo_y_es_idempotente() {
    let (c, a) = tabla().await;
    let t = th("compra-1");
    for n in 0..3 {
        assert_eq!(a.alta(&familia(&fid(n), 1, "compra-1"), &t, 3).await.unwrap(), Alta::Nueva);
    }
    let f = fid(0);
    // Más de 25 ítems para pasar por varios BatchWriteItem.
    let dias: Vec<_> = (0..40u64).map(|n| (bluetalk_api::fecha::dia_civil(AHORA - n * 86_400), vec![7; 64])).collect();
    for trozo in dias.chunks(7) {
        a.guardar_dias(&f, trozo, 1).await.unwrap();
    }
    a.guardar_respaldo(&f, b"copia", 1).await.unwrap();
    a.consumir_cuota(&f, "dias_put", "2026-11-26", 1).await.unwrap();
    a.guardar_dias(&fid(1), &[("2026-11-26".into(), b"otro".to_vec())], 1).await.unwrap();

    a.borrar_familia(&f, &t).await.unwrap();
    assert!(a.familia(&f).await.unwrap().is_none());
    assert!(a.leer_dias(&f, "2000-01-01", 62).await.unwrap().is_empty());
    assert!(a.leer_respaldo(&f).await.unwrap().is_none());
    // La cuota del día sigue gastada.
    assert!(!a.consumir_cuota(&f, "dias_put", "2026-11-26", 1).await.unwrap());
    // Las otras familias no se tocan.
    assert_eq!(a.leer_dias(&fid(1), "2000-01-01", 62).await.unwrap().len(), 1);
    assert!(a.familia(&fid(1)).await.unwrap().is_some());
    // El cupo se liberó.
    assert_eq!(a.alta(&familia(&fid(3), 1, "compra-1"), &t, 3).await.unwrap(), Alta::Nueva);

    // Idempotente, también con un token que nunca existió.
    a.borrar_familia(&f, &t).await.unwrap();
    a.borrar_familia(&fid(7), &th("nunca")).await.unwrap();
    assert!(item(&c, &format!("T#{}", th("nunca")), "META").await.is_none());
}

#[tokio::test]
#[ignore = "requiere aws-emu"]
async fn contadores_suman_uno_por_par() {
    let (c, a) = tabla().await;
    let pares = |v: &[(&str, &str)]| v.iter().map(|(f, t)| (f.to_string(), t.to_string())).collect::<Vec<_>>();
    a.sumar_contadores("2026-W48", &pares(&[("comunicar", "1-5"), ("calma", "0")])).await.unwrap();
    a.sumar_contadores("2026-W48", &pares(&[("comunicar", "1-5")])).await.unwrap();
    assert_eq!(num(&item(&c, "C#2026-W48", "comunicar#1-5").await.unwrap(), "n"), 2);
    assert_eq!(num(&item(&c, "C#2026-W48", "calma#0").await.unwrap(), "n"), 1);
}

#[tokio::test]
#[ignore = "requiere aws-emu"]
async fn token_de_integridad_se_usa_una_sola_vez() {
    let (c, a) = tabla().await;
    let clave = hex_sha(b"hash|1795651200000");
    assert!(a.usar_token(&clave, 777).await.unwrap());
    assert!(!a.usar_token(&clave, 888).await.unwrap());
    assert!(a.usar_token(&hex_sha(b"otro"), 777).await.unwrap());
    assert_eq!(num(&item(&c, &format!("U#{clave}"), "META").await.unwrap(), "ttl"), 777);
}
