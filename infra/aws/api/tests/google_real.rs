//! Cliente real de Google sin red: se prueban el parseo de las respuestas (fixtures
//! sintéticas escritas a mano según la documentación pública), la afirmación JWT y que un
//! token peligroso no llegue a la URL. Ninguna prueba abre conexiones.

use aws_lc_rs::encoding::AsDer;
use aws_lc_rs::rsa::{KeyPair, KeySize};
use aws_lc_rs::signature::{KeyPair as _, RSA_PKCS1_2048_8192_SHA256, UnparsedPublicKey};
use aws_smithy_types::base64;
use bluetalk_api::error::ErrorApi;
use bluetalk_api::estado::Google;
use bluetalk_api::fecha::segundos_rfc3339;
use bluetalk_api::google_real::{CuentaServicio, GoogleReal, afirmacion_jwt, cuenta_desde_json, leer_suscripcion, leer_veredicto};

const PRODUCTO: &str = "bluetalk_familia";
const AHORA: u64 = 1_795_651_200; // 2026-11-26T00:00:00Z
const EMAIL: &str = "prueba@proyecto-sintetico.iam.gserviceaccount.com";

fn fixture(nombre: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{nombre}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// Clave RSA SINTÉTICA, generada en cada ejecución: solo pruebas, nunca una clave real.
fn cuenta_sintetica() -> (CuentaServicio, KeyPair) {
    let kp = KeyPair::generate(KeySize::Rsa2048).unwrap();
    let b64 = base64::encode(kp.as_der().unwrap().as_ref());
    let lineas: Vec<&str> = b64.as_bytes().chunks(64).map(|c| std::str::from_utf8(c).unwrap()).collect();
    let pem = format!("-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n", lineas.join("\n"));
    let json = serde_json::json!({ "type": "service_account", "client_email": EMAIL, "private_key": pem }).to_string();
    (cuenta_desde_json(&json).unwrap(), kp)
}

fn b64url(s: &str) -> Vec<u8> {
    let mut t: String = s.chars().map(|c| match c { '-' => '+', '_' => '/', c => c }).collect();
    while !t.len().is_multiple_of(4) {
        t.push('=');
    }
    base64::decode(t).unwrap()
}

fn es_interno(r: Result<impl Sized, ErrorApi>) -> bool {
    matches!(r, Err(ErrorApi::Interno(_)))
}

// --- Suscripciones -------------------------------------------------------------------------

#[test]
fn activa_da_activa_con_fin_y_reconocida() {
    let s = leer_suscripcion(&fixture("activa.json"), PRODUCTO).unwrap();
    assert!(s.activa);
    assert_eq!(s.producto, PRODUCTO);
    assert_eq!(s.fin, 1_798_279_200); // 2026-12-26T10:00:00.123Z sin la fracción
    assert!(s.reconocida);
}

#[test]
fn periodo_de_gracia_cuenta_como_activa() {
    let s = leer_suscripcion(&fixture("gracia.json"), PRODUCTO).unwrap();
    assert!(s.activa);
    assert_eq!(s.fin, 1_795_946_400); // 2026-11-29T10:00:00.5Z
    assert!(!s.reconocida);
}

#[test]
fn cancelada_y_vencida_no_es_activa() {
    let s = leer_suscripcion(&fixture("cancelada_vencida.json"), PRODUCTO).unwrap();
    assert!(!s.activa);
    assert_eq!(s.fin, 1_793_008_800); // 2026-10-26T10:00:00Z
}

#[test]
fn cancelada_con_periodo_pagado_sigue_activa_hasta_expiry() {
    // Google: CANCELED = cancelada pero sin vencer; el acceso dura hasta expiryTime.
    let s = leer_suscripcion(&fixture("cancelada_vigente.json"), PRODUCTO).unwrap();
    assert!(s.activa);
    assert_eq!(s.fin, 1_798_279_200); // 2026-12-26T10:00:00Z
}

#[test]
fn otro_producto_no_es_activa() {
    let s = leer_suscripcion(&fixture("otro_producto.json"), PRODUCTO).unwrap();
    assert!(!s.activa);
    assert_ne!(s.producto, PRODUCTO);
}

#[test]
fn prueba_gratis_es_activa() {
    let s = leer_suscripcion(&fixture("prueba_gratis.json"), PRODUCTO).unwrap();
    assert!(s.activa);
    assert_eq!(s.fin, 1_796_292_000); // 2026-12-03T10:00:00.000Z
    assert!(!s.reconocida);
}

#[test]
fn fin_es_el_mayor_expiry_de_los_items_del_producto() {
    let json = r#"{"subscriptionState":"SUBSCRIPTION_STATE_ACTIVE","lineItems":[
        {"productId":"bluetalk_familia","expiryTime":"2026-12-01T00:00:00Z"},
        {"productId":"otro","expiryTime":"2030-01-01T00:00:00Z"},
        {"productId":"bluetalk_familia","expiryTime":"2026-12-26T10:00:00.999999999Z"}]}"#;
    let s = leer_suscripcion(json, PRODUCTO).unwrap();
    assert!(s.activa);
    assert_eq!(s.fin, 1_798_279_200);
}

#[test]
fn suscripcion_mal_formada_nunca_es_activa() {
    // JSON roto o tipos inesperados: Interno.
    for json in ["", "no es json", "[", r#"{"lineItems":"CANARIO-SECRETO"}"#] {
        let r = leer_suscripcion(json, PRODUCTO);
        match r {
            Err(ErrorApi::Interno(m)) => assert!(!m.contains("CANARIO"), "el detalle no copia valores: {m}"),
            otro => panic!("esperaba Interno para {json:?}, llegó {otro:?}"),
        }
    }
    // Campos ausentes: no activa.
    for json in ["{}", r#"{"subscriptionState":"SUBSCRIPTION_STATE_ACTIVE"}"#, r#"{"lineItems":[{"productId":"bluetalk_familia","expiryTime":"2026-12-26T10:00:00Z"}]}"#] {
        assert!(!leer_suscripcion(json, PRODUCTO).unwrap().activa, "{json}");
    }
    // Activa pero sin fin legible: Interno (no se inventa un fin).
    for item in [r#"{"productId":"bluetalk_familia"}"#, r#"{"productId":"bluetalk_familia","expiryTime":"mañana"}"#] {
        let json = format!(r#"{{"subscriptionState":"SUBSCRIPTION_STATE_ACTIVE","lineItems":[{item}]}}"#);
        assert!(es_interno(leer_suscripcion(&json, PRODUCTO)), "{json}");
    }
}

// --- RFC 3339 ------------------------------------------------------------------------------

#[test]
fn rfc3339_con_y_sin_fracciones() {
    assert_eq!(segundos_rfc3339("2026-12-26T10:00:00.123Z"), Some(1_798_279_200));
    assert_eq!(segundos_rfc3339("2026-12-26T10:00:00Z"), Some(1_798_279_200));
    assert_eq!(segundos_rfc3339("1970-01-01T00:00:00Z"), Some(0));
    assert_eq!(segundos_rfc3339("2028-02-29T23:59:59.1Z"), Some(1_835_481_599));
    for malo in ["", "2026-12-26", "2026-12-26T10:00:00", "2026-12-26T10:00:00.Z", "2026-02-30T10:00:00Z", "2026-12-26T24:00:00Z", "2026-12-26T10:60:00Z", "2026-12-26T10:00:00+01:00", "1969-12-31T23:59:59Z", "2026-12-26T1a:00:00Z"] {
        assert_eq!(segundos_rfc3339(malo), None, "{malo}");
    }
}

// --- Play Integrity ------------------------------------------------------------------------

#[test]
fn veredicto_ok_es_reconocido_e_integro() {
    let v = leer_veredicto(&fixture("veredicto_ok.json")).unwrap();
    assert!(v.reconocida);
    assert!(v.dispositivo_ok);
    assert_eq!(v.paquete, "com.limitcodev.bluetalk");
    assert_eq!(v.hash_peticion, "2c26b46b68ffc68ff99b453c1d30413413422d706483bfa0f98a5e886266e7ae");
    assert_eq!(v.timestamp_ms, 1_795_651_200_000);
}

#[test]
fn veredicto_instalada_por_fuera_de_play_no_es_reconocida() {
    let v = leer_veredicto(&fixture("veredicto_sideload.json")).unwrap();
    assert!(!v.reconocida);
}

#[test]
fn veredicto_mal_formado_no_es_integro() {
    for json in ["", "{}", r#"{"tokenPayloadExternal":{}}"#, r#"{"tokenPayloadExternal":{"requestDetails":{"requestPackageName":"p","requestHash":"h","timestampMillis":"ayer"}}}"#] {
        assert!(es_interno(leer_veredicto(json)), "{json}");
    }
    // Sin veredictos de app ni de dispositivo: no reconocido ni íntegro.
    let json = r#"{"tokenPayloadExternal":{"requestDetails":{"requestPackageName":"p","requestHash":"h","timestampMillis":"1"},"deviceIntegrity":{}}}"#;
    let v = leer_veredicto(json).unwrap();
    assert!(!v.reconocida && !v.dispositivo_ok);
}

// --- Cuenta de servicio y JWT --------------------------------------------------------------

#[test]
fn afirmacion_jwt_rs256_con_alcance_y_una_hora() {
    let (cuenta, kp) = cuenta_sintetica();
    let jwt = afirmacion_jwt(&cuenta, AHORA).unwrap();
    let partes: Vec<&str> = jwt.split('.').collect();
    assert_eq!(partes.len(), 3);

    let cabecera: serde_json::Value = serde_json::from_slice(&b64url(partes[0])).unwrap();
    assert_eq!(cabecera["alg"], "RS256");
    let c: serde_json::Value = serde_json::from_slice(&b64url(partes[1])).unwrap();
    assert_eq!(c["iss"], EMAIL);
    assert_eq!(c["aud"], "https://oauth2.googleapis.com/token");
    assert_eq!(c["scope"], "https://www.googleapis.com/auth/androidpublisher https://www.googleapis.com/auth/playintegrity");
    assert_eq!(c["iat"], AHORA);
    assert_eq!(c["exp"].as_u64().unwrap() - c["iat"].as_u64().unwrap(), 3600);

    // Firmada con la clave de la cuenta.
    let firmado = format!("{}.{}", partes[0], partes[1]);
    let publica = UnparsedPublicKey::new(&RSA_PKCS1_2048_8192_SHA256, kp.public_key().as_ref());
    publica.verify(firmado.as_bytes(), &b64url(partes[2])).unwrap();
}

#[test]
fn cuenta_mal_formada_es_interno_sin_copiar_la_clave() {
    let casos = [
        "no es json",
        "{}",
        r#"{"client_email":"x@y","private_key":"CLAVE-CANARIO"}"#,
        r#"{"client_email":"x@y","private_key":"-----BEGIN PRIVATE KEY-----\nQ0xBVkUtQ0FOQVJJTw==\n-----END PRIVATE KEY-----\n"}"#,
    ];
    for json in casos {
        match cuenta_desde_json(json) {
            Err(ErrorApi::Interno(m)) => assert!(!m.contains("CANARIO") && !m.contains("Q0xBVkU"), "{m}"),
            Err(e) => panic!("esperaba Interno, llegó {e:?}"),
            Ok(_) => panic!("aceptó una cuenta inválida: {json}"),
        }
    }
}

// --- URLs: un token no puede cambiar la ruta (se rechaza antes de abrir red) ----------------

#[tokio::test]
async fn token_con_caracteres_de_url_no_sale_y_no_es_activa() {
    let (cuenta, _) = cuenta_sintetica();
    let g = GoogleReal::nuevo(cuenta, "com.limitcodev.bluetalk", PRODUCTO).unwrap();
    for malo in ["", "a/b", "a?b=1", "a#b", "..", ".", "a%2Fb", "a b", "a\nb", "ñ"] {
        let s = g.suscripcion(malo).await.unwrap();
        assert!(!s.activa, "{malo:?}");
        assert!(g.reconocer(PRODUCTO, malo).await.is_err(), "{malo:?}");
    }
}

#[test]
fn paquete_invalido_no_construye_el_cliente() {
    let (cuenta, _) = cuenta_sintetica();
    assert!(es_interno(GoogleReal::nuevo(cuenta, "com.x/../y", PRODUCTO)));
}
