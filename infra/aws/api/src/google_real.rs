//! Cliente real de Google: Android Publisher (suscripciones) y Play Integrity, con una
//! cuenta de servicio (JWT RS256 → token OAuth). Nunca se registran tokens, cuerpos ni la
//! clave: los `ErrorApi::Interno` solo dicen la operación y el estado HTTP.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use reqwest::header::CONTENT_TYPE;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::error::ErrorApi;
use crate::estado::Google;
use crate::fecha::segundos_rfc3339;
use crate::google::{Suscripcion, Veredicto};

type R<T> = Result<T, ErrorApi>;

const URL_TOKEN: &str = "https://oauth2.googleapis.com/token";
const PUBLISHER: &str = "https://androidpublisher.googleapis.com/androidpublisher/v3/applications";
const INTEGRITY: &str = "https://playintegrity.googleapis.com/v1";
const ALCANCE: &str = "https://www.googleapis.com/auth/androidpublisher https://www.googleapis.com/auth/playintegrity";
/// Tope por llamada a Google; hasta 4 llamadas caben en los 15 s de la Lambda.
const TIEMPO_MAX: Duration = Duration::from_secs(3);
/// El token OAuth se renueva cuando le quedan menos de 60 s.
const MARGEN_TOKEN: u64 = 60;

fn interno(m: &str) -> ErrorApi {
    ErrorApi::Interno(format!("google: {m}"))
}

/// Sin la URL: lleva el token de compra.
fn red(op: &str, e: &reqwest::Error) -> ErrorApi {
    interno(&format!("{op}: {}", if e.is_timeout() { "timeout" } else { "red" }))
}

/// Solo `[A-Za-z0-9._-]` y al menos una letra o cifra: ni `/`, `?`, `#`, `%` ni `.`/`..`
/// pueden cambiar la URL. Los tokens de compra de Play y los nombres de paquete y producto
/// cumplen esto.
fn segmento_seguro(s: &str) -> bool {
    s.len() <= 4096 && s.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c)) && s.bytes().any(|c| c.is_ascii_alphanumeric())
}

fn ahora() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Cuenta de servicio de Google con la clave ya leída. Sin `Debug`: no se puede registrar.
pub struct CuentaServicio {
    email: String,
    clave: EncodingKey,
}

#[derive(Deserialize)]
struct CuentaJson {
    client_email: String,
    private_key: String,
}

/// Lee el JSON de la cuenta de servicio y comprueba que la clave firma (una vez, al arrancar).
pub fn cuenta_desde_json(s: &str) -> R<CuentaServicio> {
    let c: CuentaJson = serde_json::from_str(s).map_err(|_| interno("cuenta de servicio ilegible"))?;
    let clave = EncodingKey::from_rsa_pem(c.private_key.as_bytes()).map_err(|_| interno("clave privada ilegible"))?;
    let cuenta = CuentaServicio { email: c.client_email, clave };
    afirmacion_jwt(&cuenta, 0)?;
    Ok(cuenta)
}

#[derive(Serialize)]
struct Reclamos<'a> {
    iss: &'a str,
    scope: &'a str,
    aud: &'a str,
    iat: u64,
    exp: u64,
}

/// JWT RS256 que se cambia por un token OAuth en `URL_TOKEN`; vale una hora.
pub fn afirmacion_jwt(c: &CuentaServicio, ahora: u64) -> R<String> {
    let r = Reclamos { iss: &c.email, scope: ALCANCE, aud: URL_TOKEN, iat: ahora, exp: ahora + 3600 };
    encode(&Header::new(Algorithm::RS256), &r, &c.clave).map_err(|_| interno("firma del JWT"))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SuscripcionV2 {
    #[serde(default)]
    subscription_state: String,
    #[serde(default)]
    acknowledgement_state: String,
    #[serde(default)]
    line_items: Vec<Item>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Item {
    #[serde(default)]
    product_id: String,
    expiry_time: Option<String>,
}

fn inactiva() -> Suscripcion {
    Suscripcion { activa: false, producto: String::new(), fin: 0, reconocida: false }
}

/// Respuesta de `subscriptionsv2`. Activa: estado `ACTIVE` o `IN_GRACE_PERIOD` (la prueba
/// gratis es `ACTIVE`) y algún ítem de `producto`; `fin` es el mayor `expiryTime` de esos ítems.
pub fn leer_suscripcion(json: &str, producto: &str) -> R<Suscripcion> {
    let s: SuscripcionV2 = serde_json::from_str(json).map_err(|_| interno("suscripción: json"))?;
    let mut fin = None;
    for i in s.line_items.iter().filter(|i| i.product_id == producto) {
        let t = i.expiry_time.as_deref().and_then(segundos_rfc3339).ok_or_else(|| interno("suscripción: expiryTime"))?;
        fin = fin.max(Some(t));
    }
    let estado_activo = matches!(
        s.subscription_state.as_str(),
        // CANCELED: cancelada pero sin vencer; Google mantiene el acceso hasta expiryTime.
        "SUBSCRIPTION_STATE_ACTIVE" | "SUBSCRIPTION_STATE_IN_GRACE_PERIOD" | "SUBSCRIPTION_STATE_CANCELED"
    );
    let producto = match fin {
        Some(_) => producto.to_string(),
        None => s.line_items.first().map(|i| i.product_id.clone()).unwrap_or_default(),
    };
    Ok(Suscripcion {
        activa: estado_activo && fin.is_some(),
        producto,
        fin: fin.unwrap_or(0),
        reconocida: s.acknowledgement_state == "ACKNOWLEDGEMENT_STATE_ACKNOWLEDGED",
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RespuestaIntegridad {
    token_payload_external: Carga,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Carga {
    request_details: Detalles,
    #[serde(default)]
    app_integrity: AppIntegrity,
    #[serde(default)]
    device_integrity: DeviceIntegrity,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Detalles {
    request_package_name: String,
    request_hash: String,
    /// int64 en JSON de proto3: llega como texto.
    timestamp_millis: String,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct AppIntegrity {
    #[serde(default)]
    app_recognition_verdict: String,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct DeviceIntegrity {
    #[serde(default)]
    device_recognition_verdict: Vec<String>,
}

/// Respuesta de `decodeIntegrityToken`. Sin veredictos de app o dispositivo: no íntegro.
pub fn leer_veredicto(json: &str) -> R<Veredicto> {
    let c = serde_json::from_str::<RespuestaIntegridad>(json).map_err(|_| interno("integrity: json"))?.token_payload_external;
    let d = c.request_details;
    Ok(Veredicto {
        paquete: d.request_package_name,
        reconocida: c.app_integrity.app_recognition_verdict == "PLAY_RECOGNIZED",
        dispositivo_ok: c.device_integrity.device_recognition_verdict.iter().any(|v| v == "MEETS_DEVICE_INTEGRITY"),
        hash_peticion: d.request_hash,
        timestamp_ms: d.timestamp_millis.parse().map_err(|_| interno("integrity: timestampMillis"))?,
    })
}

#[derive(Deserialize)]
struct TokenOauth {
    access_token: String,
    expires_in: u64,
}

pub struct GoogleReal {
    http: reqwest::Client,
    cuenta: CuentaServicio,
    paquete: String,
    /// Necesario para aplicar la regla de `activa` en `suscripcion`, que no lo recibe.
    producto: String,
    /// Token OAuth y su vencimiento (segundos Unix).
    token: Mutex<Option<(String, u64)>>,
}

impl GoogleReal {
    pub fn nuevo(cuenta: CuentaServicio, paquete: &str, producto: &str) -> R<Self> {
        if !segmento_seguro(paquete) || !segmento_seguro(producto) {
            return Err(interno("paquete o producto inválido"));
        }
        let http = reqwest::Client::builder().timeout(TIEMPO_MAX).build().map_err(|_| interno("cliente http"))?;
        Ok(Self { http, cuenta, paquete: paquete.into(), producto: producto.into(), token: Mutex::new(None) })
    }

    async fn acceso(&self) -> R<String> {
        let ahora = ahora();
        let mut cache = self.token.lock().await;
        if let Some((t, vence)) = cache.as_ref()
            && ahora + MARGEN_TOKEN < *vence
        {
            return Ok(t.clone());
        }
        let jwt = afirmacion_jwt(&self.cuenta, ahora)?;
        let cuerpo = format!("grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Ajwt-bearer&assertion={jwt}");
        let r = self.http.post(URL_TOKEN).header(CONTENT_TYPE, "application/x-www-form-urlencoded").body(cuerpo).send().await.map_err(|e| red("token", &e))?;
        if !r.status().is_success() {
            return Err(interno(&format!("token: {}", r.status().as_u16())));
        }
        let texto = r.text().await.map_err(|e| red("token", &e))?;
        let t: TokenOauth = serde_json::from_str(&texto).map_err(|_| interno("token: json"))?;
        *cache = Some((t.access_token.clone(), ahora + t.expires_in));
        Ok(t.access_token)
    }

    /// Envía con el token OAuth y devuelve el estado HTTP y el cuerpo.
    async fn enviar(&self, p: reqwest::RequestBuilder, op: &str) -> R<(u16, String)> {
        let r = p.bearer_auth(self.acceso().await?).send().await.map_err(|e| red(op, &e))?;
        let estado = r.status().as_u16();
        Ok((estado, r.text().await.map_err(|e| red(op, &e))?))
    }
}

impl Google for GoogleReal {
    async fn integridad(&self, token: &str) -> R<Veredicto> {
        let url = format!("{INTEGRITY}/{}:decodeIntegrityToken", self.paquete);
        let cuerpo = serde_json::json!({ "integrityToken": token }).to_string();
        match self.enviar(self.http.post(url).header(CONTENT_TYPE, "application/json").body(cuerpo), "integrity").await? {
            (200..=299, c) => leer_veredicto(&c),
            // Token de Integrity inválido o caducado: culpa del cliente.
            (400, _) => Err(ErrorApi::Token),
            (e, _) => Err(interno(&format!("integrity: {e}"))),
        }
    }

    async fn suscripcion(&self, token: &str) -> R<Suscripcion> {
        if !segmento_seguro(token) {
            return Ok(inactiva());
        }
        let url = format!("{PUBLISHER}/{}/purchases/subscriptionsv2/tokens/{token}", self.paquete);
        match self.enviar(self.http.get(url), "suscripción").await? {
            (200..=299, c) => leer_suscripcion(&c, &self.producto),
            // Decisión: token de compra inválido, desconocido o purgado (400/404/410) = no activa
            // (402 al activar; al leer rige la gracia de 30 días). 401/403/429/5xx/timeout son
            // fallos nuestros o de Google: 500 sin marcar la familia como vencida.
            (400 | 404 | 410, _) => Ok(inactiva()),
            (e, _) => Err(interno(&format!("suscripción: {e}"))),
        }
    }

    async fn reconocer(&self, producto: &str, token: &str) -> R<()> {
        if !segmento_seguro(producto) || !segmento_seguro(token) {
            return Err(interno("reconocer: segmento inválido"));
        }
        let url = format!("{PUBLISHER}/{}/purchases/subscriptions/{producto}/tokens/{token}:acknowledge", self.paquete);
        match self.enviar(self.http.post(url).header(CONTENT_TYPE, "application/json").body("{}"), "reconocer").await?.0 {
            200..=299 => Ok(()),
            e => Err(interno(&format!("reconocer: {e}"))),
        }
    }
}
