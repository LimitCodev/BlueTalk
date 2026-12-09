# Plan 7: legal, Seguridad de los datos, capturas, versión 1.1.0+2 y AAB

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** que la versión con la Suscripción Familia (`1.1.0+2`) llegue a Google Play con unos textos legales que dicen exactamente lo que hace la app y lo que ya se declaró en Seguridad de los datos, con una página pública para borrar los datos, unas capturas sin la cinta DEBUG, un AAB firmado y verificado, y los pasos de Play Console repartidos entre el agente y el dueño.

**Architecture:**
- Los textos maestros siguen en `docs/legal/*.md`. La app lleva un espejo en `textos_legales.dart`. Una prueba nueva exige que el espejo diga lo mismo que el `.md` en la edición `play`.
- La web legal se genera con pandoc (`scripts/aws/publicar_legal.sh`, en simulación) y se publica en la rama `gh-pages` de `LimitCodev/BlueTalk`. Así se publicó la 1.3.0 (commit `801e4e0` de `origin/gh-pages`), y de ahí salen las URL `https://limitcodev.github.io/BlueTalk/…` que ya están en Play Console.
- `scripts/build-aab.sh` pasa a la app los valores de la nube. Un script nuevo, `scripts/verificar-aab.sh`, comprueba cada AAB antes de subirlo.

**Tech Stack:** Flutter (Dart `^3.12.2`), `flutter_test`, `integration_test` y `flutter_driver` (ya están en `dev_dependencies`), bash, pandoc 3.11, `jarsigner`/`keytool` (JDK), `readelf`, `unzip` y `strings`. Play Console se maneja con el navegador (skill `claude-in-chrome`). **Ninguna dependencia nueva.**

**Spec:** `docs/superpowers/specs/2026-11-26-suscripcion-familia-nube-design.md` (§3, §7, §9, §10 «Legal», «Versión» y «Fin de la suscripción», §11 bis, §12 «Play» y §14). Decisiones de Play: `dudas_playstore_bluetalk.md` (D-1 resuelta el 28-nov, D-2 y D-3). Trámites del dueño: `docs/informes/solo-el-dueno-2026-11-26.md`.

**Serie:** Plan 1 → Plan 2 → Plan 3 → Plan 4 → Plan 5 → Plan 6 → **Plan 7 (este)**.

**Depende de:**
- Tareas 1, 2 y 3: de nada. Solo tocan textos y scripts, y pueden hacerse ya.
- Tarea 3, paso de `versionApp`: del Plan 6 (`lib/core/nube/config_nube.dart`). Si el Plan 6 aún no está hecho, ese paso se salta y se anota.
- Tareas 4, 6 y 7: de los Planes 2–6 completos y en verde en este worktree. Las capturas necesitan `FamiliaScreen` y el AAB necesita la nube.
- Tarea 5: de la cuenta de AWS y del OK del dueño.

**Situación al escribir el plan (28-nov-2026, aviso del coordinador):**
- El keystore existe en `~/keystores/bluetalk-release.keystore`, con el alias `bluetalk`, y existe `android/key.properties` (en `.gitignore`). Desde la jaula del agente, `~/keystores/` se ve vacío: **NO VERIFICADO** si la jaula lo oculta. Si `build-aab.sh` dice `BLOQUEADO`, el AAB lo compila el controlador o el dueño en una terminal normal.
- `pubspec.yaml` ya dice `1.0.0+1` (commit `18d6dd1`). Ese AAB, sin nube, se usa para empezar ya la prueba interna y la cerrada, para que corran los 14 días. **Por eso la versión con nube de este plan es `1.1.0+2`**, no `1.0.0+1`.

## Global Constraints

- **Solo la edición `play`** lleva `INTERNET`, `com.android.vending.BILLING`, Integrity y el escáner. La edición `directa` sigue sin nube y sin `BILLING`. Comparte el texto legal, y por eso cada parte nueva de nube lleva en su título «(solo en la versión de Google Play)».
- `versionLegal = '1.4.0'`. Los cambios son sustanciales: quien aceptó la `1.3.0` debe volver a aceptar (`legal_controller.dart:54` ya lo hace al comparar versiones).
- **Borrador:** los tres `.md` y el espejo llevan, debajo de la versión, la línea `**Estado:** borrador pendiente de revisión legal.` Esa línea solo la quita el dueño, después de que él y un abogado aprueben los textos. Con ella no se publica la web y no se sube el AAB a la prueba cerrada. La prueba interna sí puede llevarla.
- Los textos legales de la edición `play` no contienen `filtro`, `vpn` ni `DNS`. Lo vigila `test/padre/edicion_play_test.dart`, y las regex de `lib/core/plataforma/edicion.dart` borrarían cualquier frase que diga «filtro».
- Formato de los `.md` legales: el parser de la app (`parsearLineas`) solo entiende `## `, `- ` y párrafos. Nada de `###`, tablas ni enlaces `[texto](url)`: las URL van escritas tal cual.
- El espejo `textos_legales.dart` está en `_deuda` con 294 líneas (`test/arquitectura/tamano_test.dart:44`). **Ese número nunca sube.** Para que quepa el texto nuevo, se quitan las líneas en blanco de dentro de las cadenas: `parsearLineas` las ignora, así que la app muestra lo mismo. Al terminar, el número de `_deuda` baja al recuento real.
- Archivos nuevos: 100 líneas como máximo (`tamano_test.dart`). `lib/app/app.dart` tiene 90 líneas y los Planes 3 y 6 le suman 4: tras este plan debe seguir en 100 o menos.
- Versión: `version: 1.1.0+2` en `pubspec.yaml` y `versionApp = '1.1.0'` (Plan 6). Cada subida posterior sube el número tras el `+`.
- AAB: `targetSdk 36`, `minSdk 24`, librerías nativas alineadas a 16 KB (`LOAD` con alineación ≥ `0x4000`), `arm64-v8a` incluido, firmado con la misma clave que el AAB `1.0.0+1`.
- Producto de Play: `bluetalk_familia` (`ConfigNube.producto`), mensual, con 7 días de prueba gratis. El precio y los países los fija el dueño. **El plan no inventa un precio**: si no lo hay, ni la captura ni la ficha lo muestran.
- Datos de prueba: el apodo ficticio `Sol` (el mismo de `integration_test/menu_capturas_test.dart`). Cuentas de testers de adultos. Nunca datos de un niño real.
- AWS real y Play Console: solo con el OK explícito del dueño en la sesión, paso por paso. Nunca se piden ni se escriben contraseñas, claves JSON ni tarjetas. Las pruebas que tocan AWS en local van por la skill `probar-aws`.
- Antes de cada commit: `timeout 600 flutter analyze` (0 problemas) y `timeout 1200 flutter test` (todo verde).
- Commits `TIPO: descripción` en español, de 70 caracteres como máximo, `git add` con rutas concretas, **sin** `Co-Authored-By` y **sin push**, salvo el push a `gh-pages` de la Tarea 6, que necesita el OK del dueño. Solo se hacen commits si el dueño los pidió en esa sesión; si no, cada tarea termina en «listo para commit».
- Lo que no se pueda comprobar se escribe como **NO VERIFICADO** en `docs/informes/plan7-publicacion-evidencia.md`.

## Contrato con Seguridad de los datos (D-1, formulario guardado el 28-nov-2026)

El texto legal debe decir esto, ni más ni menos. Las frases entre comillas las fija la prueba de la Tarea 1.

| Formulario de Play | Lo que dice la política (§8–§10 de la 1.4.0) |
|---|---|
| Recopila: sí · Comparte: no · Cifrado en tránsito: sí · Sin cuentas | «Ninguno se comparte con terceros», «cifrados en tránsito», «No hay cuentas» |
| «Historial de compras»: token de compra; no efímero, opcional; fines «Funciones de la app» y «Seguridad, cumplimiento y prevención de fraudes» | token de compra de Google Play, guardado en la ficha de la familia |
| «Dispositivo u otros IDs»: `fid` aleatorio; no efímero, opcional; fin «Funciones de la app» | «No es un identificador del dispositivo» |
| «Interacciones en la app»: contadores; no efímero, opcional; fin «Estadísticas» | §9, apagados por defecto |
| No declarado: días y copia de seguridad | «van cifrados de extremo a extremo» |
| Borrado (pregunta opcional, sin responder) | `https://limitcodev.github.io/BlueTalk/borrado.html` (Tarea 2) |

Plazos que fija el servidor (se comprueban en el código en la Tarea 1, paso 1):

| Dato | Plazo | Dónde |
|---|---|---|
| Resumen de un día | 400 días desde la subida | `infra/aws/api/src/dias.rs` (`TTL_DIAS`) |
| Copia de seguridad | 400 días desde la última subida | `src/respaldo.rs` (`TTL_RESPALDO`) |
| Lectura y restauración tras el fin del pago | 30 días | `src/vigencia.rs` (`GRACIA_LECTURA = 2_592_000`) |
| Ficha de la familia (`fid`, `wh`, token de compra) | fin de la suscripción + 90 días | Plan 1, Global Constraints, y `src/dynamo.rs` |
| Cuotas del día | 48 horas (`ttl = ahora + 172 800`); el borrado **no** las quita | `src/estado.rs` (`borrar_familia`) |
| Huella del veredicto de Integrity de los contadores | 10 minutos (`TTL_TOKEN_USADO = 600`) | `src/contadores.rs` |
| Registros de la Lambda | 3 días, sin cuerpos, IP ni cabeceras | Plan 1, Global Constraints |
| Totales de los contadores `C#<semana>` | sin plazo (son anónimos) | Plan 1, Tarea 6 |

**Ojo:** la spec §10 dice «todo se borra a los 90 días por TTL», pero los días y la copia caducan a los 400 días desde la subida, no a los 90 desde el fin. El texto legal dice la verdad del código: a los 90 días se borra la ficha, y sin ella nadie puede leer lo que quede. Si el dueño prefiere que todo se borre a los 90 días, es un cambio del servidor (Plan 1) y no de este plan.

## Review Focus

1. **El texto promete un borrado que el servidor no hace.** La política y la página de borrado tienen que decir qué se conserva: las cuotas durante 48 h, los días cifrados hasta 400 días tras la ficha, los totales anónimos y los registros de Google. Nunca «se borra todo». La prueba fija los plazos (Tareas 1 y 2).
2. **La política y Seguridad de los datos dicen cosas distintas.** Google rechaza una declaración que no coincide con la app. Cada fila del contrato de arriba tiene su frase fijada en `legal_nube_test.dart` (Tarea 1).
3. **Alguien que aceptó la 1.3.0 entra al modo padre sin aceptar la 1.4.0.** Debe volver a la pantalla legal. La prueba de versión anterior pasa a usar `1.3.0` (Tarea 1).
4. **La versión 1.1.0+2 sale sin nube o con `BILLING` en `directa`.** Si `build-aab.sh` recibe una configuración de la nube a medias, debe parar. Con `CON_NUBE=1`, `verificar-aab.sh` exige `INTERNET` y `BILLING`, y la Tarea 3 comprueba el manifiesto de `directa` (Tareas 3 y 6).
5. **La web publicada todavía dice «borrador», o se publica antes de la aprobación legal.** Si queda la marca, `publicar_legal.sh` se niega con `DE_VERDAD=1`, y la Tarea 6 busca la marca en el HTML antes del push (Tareas 2 y 6).

---

### Tarea 1: política y términos 1.4.0 (borrador) y su espejo en la app

**Files:**
- Modify: `docs/legal/PRIVACIDAD.md`, `docs/legal/TERMINOS_Y_CONDICIONES.md`
- Modify: `lib/features/padre/legal/textos_legales.dart`: `versionLegal`, `fechaEfectivaLegal`, las dos cadenas y la cabecera del archivo, sin líneas en blanco dentro de las cadenas
- Modify: `test/arquitectura/tamano_test.dart:44`: el tope baja al recuento real y el comentario pasa a decir `texto legal 1.4.0`
- Modify: `test/padre/legal_test.dart`: `'1.3.0'` pasa a `'1.4.0'` en las líneas 85, 91 y 159, y la aceptación «de una versión anterior» pasa de `"1.0.0"` a `"1.3.0"`
- Modify: `test/padre/harness.dart:333`: `aceptacionLegalDePrueba()` usa `$versionLegal` (con el import de `textos_legales.dart`) en lugar del literal
- Create: `test/padre/legal_nube_test.dart`

**Interfaces:**
- Consumes: `parsearLineas`, `politicaDePrivacidad`, `terminosYCondiciones` y `versionLegal` (ya existen); los textos de botones de los Planes 3, 4 y 6: `Suscripción Familia`, `Borrar todo de la nube`, `Borrar de la nube` y `Ayudar a mejorar BlueTalk`.
- Produces: `versionLegal == '1.4.0'`. La Tarea 2 añade sus casos a `legal_nube_test.dart`.

- [ ] **Step 1: comprobar los hechos en el código antes de redactar.** Cada comando debe dar lo que dice la tabla de plazos. Si algo no coincide, manda el código: se corrige la tabla del texto y se anota en el informe.
  - `grep -n "TTL_DIAS\|TTL_RESPALDO\|GRACIA_LECTURA\|TTL_TOKEN_USADO" infra/aws/api/src/*.rs`
  - `grep -n "172_800\|90 \* 86_400\|7_776_000" infra/aws/api/src/*.rs`. Si la ficha (`fin + 90 días`) o la cuota (48 h) no aparecen, hay que parar: **BLOQUEADO** hasta que el Plan 1, Tarea 6, esté hecho.
  - En `infra/aws/api/src/dynamo.rs`, mirar si la ligadura `T#<sha256(token)>` tiene `ttl` o si se borra cuando se queda sin `fid`. Esto elige la frase de la Tarea 2.
  - La lista blanca de la copia del Plan 4, Tarea 5 (en `lib/features/padre/familia/`). Solo se pueden **quitar** de la viñeta de la copia de §8 cosas que no se suban; nunca se añaden.
  - `funcionesContador` del Plan 6: deben ser las 6 funciones que nombra §9.
- [ ] **Step 2: prueba que falla.** `test/padre/legal_nube_test.dart` (≤100 líneas):

```dart
List<String> _lineas(String t) => [for (final l in parsearLineas(t)) l.texto];
String _md(String ruta) => File(ruta).readAsStringSync().replaceAll('**', '');

test('el espejo de la app dice lo mismo que docs/legal en Play', () {
  expect(_lineas(politicaDePrivacidad), _lineas(_md('docs/legal/PRIVACIDAD.md')));
  expect(_lineas(terminosYCondiciones), _lineas(_md('docs/legal/TERMINOS_Y_CONDICIONES.md')));
});
test('versión 1.4.0 en la app y en los .md', () {
  expect(versionLegal, '1.4.0');
  for (final t in [politicaDePrivacidad, terminosYCondiciones]) {
    expect(t, contains('Versión: 1.4.0'));
  }
});
test('la política dice lo declarado en Seguridad de los datos', () {
  for (final f in ['«Historial de compras»', '«Dispositivo u otros IDs»',
      '«Interacciones en la app»', '«Funciones de la app»',
      '«Seguridad, cumplimiento y prevención de fraudes»', '«Estadísticas»',
      'No es un identificador del dispositivo', 'Ninguno se comparte con terceros',
      'cifrados en tránsito', 'cifrado de extremo a extremo', 'token de compra']) {
    expect(politicaDePrivacidad, contains(f), reason: f);
  }
});
test('los plazos son los del servidor', () {
  for (final f in ['400 días después de subirse', '400 días después de la última',
      '90 días después de que termine la suscripción', 'Durante 30 días',
      'a las 48 horas', 'a los 3 días']) {
    expect(politicaDePrivacidad, contains(f), reason: f);
  }
});
test('lo de la nube se presenta como solo de Google Play', () {
  expect(politicaDePrivacidad, contains('8. Suscripción Familia y nube cifrada (solo en la versión de Google Play)'));
  expect(politicaDePrivacidad, contains('9. Contadores anónimos de investigación (solo en la versión de Google Play)'));
  expect(terminosYCondiciones, contains('17. Suscripción Familia (solo en la versión de Google Play)'));
});
test('no quedan restos de la 1.3.0', () {
  expect(politicaDePrivacidad, isNot(contains('Supabase')));
  expect(terminosYCondiciones, isNot(contains('No se ofrecen pagos')));
});
```

- [ ] **Step 3:** `timeout 300 flutter test test/padre/legal_nube_test.dart test/padre/legal_test.dart`. Esperado: FAIL (versión `1.3.0`, frases ausentes).
- [ ] **Step 4: redactar los `.md`.** Cabecera de los dos documentos:

```text
**Fecha de entrada en vigencia:** 28 de noviembre de 2026
**Versión:** 1.4.0
**Estado:** borrador pendiente de revisión legal.
```

  La fecha es la del borrador; el dueño la cambia a la de publicación cuando quite la marca. El pie (`Última actualización…`) dice la misma fecha y `versión 1.4.0`.

  **`PRIVACIDAD.md`.** Cambios respecto de la 1.3.0, con los apartados renumerados así: 8 nube, 9 contadores, 10 conservación, 11 derechos, 12 seguridad, 13 terceros, 14 cambios, 15 contacto.
  - **§2** pasa a llamarse `## 2. Principio general: sin la suscripción, los datos se quedan en el teléfono`. Viñetas:
    - «No hay cuentas, ni inicio de sesión con correo o teléfono.»
    - «No hay publicidad, ni SDK de analítica, ni herramientas de seguimiento de terceros.»
    - «Solo dos funciones usan internet. Las dos son opcionales y las activa una persona adulta en la zona de adultos, después del PIN: la Suscripción Familia (apartado 8) y los contadores anónimos (apartado 9). Sin ellas, la app no envía nada a servidores del desarrollador.»
  - **§4:** la viñeta «Datos de uso enviados a terceros.» pasa a ser «Datos vendidos o compartidos con terceros.».
  - **§6:** se añade «Las funciones de los apartados 8 y 9 se basan, además, en que la persona adulta las activa expresamente después del PIN. Puede retirar ese consentimiento apagándolas o borrando la nube (apartado 10).»
  - **§7:** se añade «La compra de la suscripción, su activación y el encendido de los contadores solo existen dentro de la zona de adultos, después del PIN. La app no usa identificadores de publicidad.»
  - **§8 (nuevo, sustituye a «Sincronización futura con la nube (Supabase)»).** Texto exacto:

```text
## 8. Suscripción Familia y nube cifrada (solo en la versión de Google Play)

La Suscripción Familia es opcional y de pago. Solo la puede contratar una persona adulta dentro de la zona de adultos, después del PIN. Si no se contrata, nada de este apartado ocurre.

Con la suscripción, el teléfono del niño sube a la nube, cifrado de extremo a extremo:

- Un resumen de cada día: cuántas veces se usó cada parte de la app, los tiempos de uso y la carita de ánimo (del 1 al 5). No incluye frases ni textos escritos.
- Una copia de seguridad semanal con el apodo, los ajustes, el horario, las frases guardadas y el historial, para recuperarlos en un teléfono nuevo. No incluye el PIN, su huella ni la aceptación de estos documentos.

Antes de salir del teléfono, cada bloque se cifra con XChaCha20-Poly1305 con una clave que se crea en el teléfono del niño y que solo tienen los teléfonos de la familia, porque se pasa con el código QR o el código de familia. Ni el desarrollador ni Amazon Web Services pueden leerlo. Quien tenga el código de familia ve los informes. Si se pierden el teléfono y el código de familia, la copia no se puede recuperar.

Para funcionar, el servidor sí ve sin cifrar lo siguiente:

- Un identificador aleatorio de la familia, creado en el teléfono. No es un identificador del dispositivo ni de publicidad, y no dice quién es la familia.
- La huella (SHA-256) del token de acceso de la familia, nunca el token.
- El token de compra de Google Play de la suscripción, para comprobar con Google que el pago está vigente, aplicar el límite de 3 teléfonos de niños por pago y prevenir fraudes.
- La fecha de cada día subido y cuántas llamadas hace la familia cada día, para aplicar los límites de uso.
- Al activar la suscripción, un token de Play Integrity que el servidor envía a Google para comprobar que la app es la original de Google Play. No se guarda.

La red de Amazon Web Services usa la dirección IP en el momento para frenar abusos. El servidor no la guarda ni la registra.

En el formulario «Seguridad de los datos» de Google Play esto figura así: «Historial de compras» (el token de compra), con los fines «Funciones de la app» y «Seguridad, cumplimiento y prevención de fraudes»; «Dispositivo u otros IDs» (el identificador aleatorio de la familia), con el fin «Funciones de la app»; e «Interacciones en la app» (los contadores del apartado 9), con el fin «Estadísticas». Los resúmenes diarios y la copia de seguridad no figuran porque van cifrados de extremo a extremo. Ninguno se comparte con terceros, todos viajan cifrados en tránsito (HTTPS) y todos son opcionales.

Cuando termina la suscripción, el teléfono deja de subir datos. Durante 30 días todavía se pueden leer los informes y restaurar la copia. La voz vuelve a ser la del teléfono, y los informes guardados en el teléfono no se pierden. Después, los datos de la nube se borran en los plazos del apartado 10.
```

  - **§9 (nuevo).** Texto exacto:

```text
## 9. Contadores anónimos de investigación (solo en la versión de Google Play)

Los contadores están apagados por defecto. Una persona adulta puede encenderlos en la zona de adultos, después del PIN, con «Ayudar a mejorar BlueTalk», y apagarlos cuando quiera. No hace falta la suscripción.

Si están encendidos, una vez por semana la app envía en qué tramo quedó el uso de seis partes (comunicar, aprender, rutinas, salud, calma y voces): 0, de 1 a 5, de 6 a 20, o 21 o más. También envía la semana del año y la versión de la app. No envía el identificador de la familia, fechas exactas, país, apodo ni nada de lo que el niño comunica.

El servidor solo suma esos tramos a un total por semana y nunca guarda un registro por teléfono. Para evitar envíos falsos, cada envío lleva un token de Play Integrity de un solo uso: el servidor lo verifica con Google y guarda una huella del veredicto durante 10 minutos para no aceptarlo dos veces.

Como los totales son anónimos, no se pueden borrar los de una familia concreta. Al apagar los contadores se borra su registro en el teléfono y no se envía nada más.
```

  - **§10 Conservación y borrado.** Se mantienen las viñetas del teléfono y se añade, antes del párrafo de las copias de Android:

```text
Datos de la nube (solo con la Suscripción Familia o los contadores):

- Cada resumen diario se borra solo 400 días después de subirse.
- La copia de seguridad se sobrescribe en cada subida y se borra sola 400 días después de la última.
- La ficha de la familia (identificador aleatorio, huella del token de acceso y token de compra) se borra sola 90 días después de que termine la suscripción. Sin esa ficha nadie puede leer los resúmenes que queden hasta su plazo, que siguen cifrados.
- Los límites de uso de cada día se borran solos a las 48 horas.
- Los registros técnicos del servidor se borran a los 3 días y no guardan el contenido de las peticiones, la dirección IP ni las cabeceras.
- Los totales anónimos de los contadores se conservan sin plazo porque no identifican a nadie.

Para borrar todo de la nube en cualquier momento, aunque la suscripción haya terminado: en el teléfono del niño, zona de adultos, PIN, Control, Suscripción Familia, «Borrar todo de la nube». Los pasos, lo que se borra y lo que se conserva están en https://limitcodev.github.io/BlueTalk/borrado.html. Borrar la nube no cancela el pago: la suscripción se cancela en Google Play.
```

  - **§11 Derechos:** el párrafo «Si en el futuro hay datos en la nube…» pasa a ser: «Los datos de la nube están cifrados y ligados solo a un identificador aleatorio, así que el desarrollador no puede saber cuáles son de una persona. Por eso su supresión se hace desde la app (apartado 10). Si ya no tienes el teléfono, se borran solos en los plazos del apartado 10.»
  - **§12 Seguridad:** dos viñetas nuevas:
    - «Con la Suscripción Familia: cifrado de extremo a extremo con XChaCha20-Poly1305 y una clave guardada en el almacén seguro de Android, que nunca llega al servidor.»
    - «Todo lo que sale del teléfono viaja por HTTPS. El servidor aplica límites de uso por familia y por dirección IP, y se pausa solo si el gasto pasa de un tope.»
  - **§13 Servicios de terceros y transferencias:** se quita «Si en el futuro se incorpora…» y se añade:

```text
Con la Suscripción Familia o los contadores intervienen dos proveedores que tratan datos por encargo del desarrollador:

- Amazon Web Services, Inc., en su región us-east-1 (Virginia del Norte, Estados Unidos): guarda los datos cifrados y los totales de los contadores.
- Google LLC (Estados Unidos): cobra la suscripción con Google Play y verifica la compra y la integridad de la app (Play Integrity).

Esto supone una transferencia internacional de datos a Estados Unidos (flujo transfronterizo, según la Ley N.º 29733 y su reglamento). Lo que Amazon Web Services guarda del niño va cifrado y Amazon Web Services no tiene la clave. No se venden datos ni se comparten con terceros con fines publicitarios.
```

  **`TERMINOS_Y_CONDICIONES.md`** (el nuevo §17 va antes del contacto, que pasa a §18):
  - **§3**, segunda viñeta: «Sin la Suscripción Familia, todos los datos que produce la app se guardan en el almacenamiento local del teléfono y no se envían a servidores del desarrollador.»
  - **§3**, cuarta viñeta: «La única función de pago es la Suscripción Familia (apartado 17), opcional y solo en la versión de Google Play. Comunicar, la voz del teléfono, las frases, las rutinas, los juegos, el modo calma y los informes del teléfono son gratis siempre.»
  - **§11:** «La app no incluye publicidad ni SDK de análisis de terceros. Los contadores anónimos son opcionales y se describen en la Política de privacidad.»
  - **§12**, viñeta nueva: «Con la Suscripción Familia o los contadores: Google Play (pago, verificación de la compra y Play Integrity) y Amazon Web Services (servidor de la nube cifrada).» El último párrafo termina en «…se aplican a la descarga de la app y a la suscripción.»
  - **§14**, párrafo nuevo: «La nube de la Suscripción Familia tiene límites de uso y puede pausarse para protegerse de abusos o de un gasto excesivo. Mientras esté pausada, la app sigue funcionando en el teléfono y vuelve a subir los datos al día siguiente.»
  - **§15**, viñeta nueva: «La pérdida de la copia de la nube si se pierden el teléfono y el código de familia: el desarrollador no tiene la clave y no puede recuperarla.»
  - **§17 (nuevo).** Texto exacto:

```text
## 17. Suscripción Familia (solo en la versión de Google Play)

- Incluye voces naturales que suenan sin internet, ver los informes en el teléfono de otro adulto o del terapeuta, y una copia de seguridad para cambiar de teléfono.
- Solo la contrata una persona adulta, dentro de la zona de adultos y después del PIN, a través de Google Play. Google Play muestra el precio y la moneda antes de pagar.
- Es mensual y se renueva sola. Cuando Google Play ofrece la prueba, los primeros 7 días son gratis (una prueba por cuenta de Google). Si se cancela antes de que termine la prueba, no se cobra.
- Un pago cubre hasta 3 teléfonos de niños. Los teléfonos de otros adultos o terapeutas solo leen los informes y no cuentan para ese límite.
- La cancelación y los reembolsos se hacen en Google Play, según sus condiciones. Si el teléfono no queda registrado en la nube en los 3 días siguientes al pago, Google Play devuelve el dinero automáticamente.
- Cuando termina, el teléfono deja de subir datos. Durante 30 días todavía se pueden leer los informes y restaurar la copia. La voz vuelve a ser la del teléfono, y los informes guardados en el teléfono no se pierden.
- El código de familia da acceso a los informes. Guárdalo junto al código de recuperación del PIN y no lo compartas: sin él no se puede recuperar la copia.
```

- [ ] **Step 5: espejo en `textos_legales.dart`.**
  - Copiar los `.md` dentro de las cadenas `r'''…'''` sin líneas en blanco. Las líneas del filtro de `directa` se conservan donde ya estaban, y los números de apartado se ajustan a los nuevos.
  - Poner `versionLegal = '1.4.0'` y `fechaEfectivaLegal = '28 de noviembre de 2026'`.
  - La cabecera del archivo deja de citar la «Ola 2»: «Espejo de `docs/legal/*.md` (lo vigila `test/padre/legal_nube_test.dart`). Sin líneas en blanco: `parsearLineas` las ignora y así el archivo cabe en su tope.»
- [ ] **Step 6:** `wc -l lib/features/padre/legal/textos_legales.dart`. Esperado: ≤294. Poner ese número en `_deuda` (`tamano_test.dart:44`).
- [ ] **Step 7:** `timeout 300 flutter test test/padre/legal_nube_test.dart test/padre/legal_test.dart test/padre/edicion_play_test.dart test/arquitectura/tamano_test.dart`. Esperado: PASS.
- [ ] **Step 8:** `timeout 600 flutter analyze` y `timeout 1200 flutter test`. Esperado: 0 problemas y todo verde.
- [ ] **Step 9:** commit `DOCS: politica y terminos 1.4.0 en borrador con la nube familiar`.

### Tarea 2: página pública para borrar los datos y sitio legal

**Files:**
- Create: `docs/legal/BORRADO_DE_DATOS.md` (no va en la app: solo en la web)
- Modify: `scripts/aws/publicar_legal.sh`: añadir `pagina BORRADO_DE_DATOS.md borrado.html "Borrar los datos de BlueTalk"` y `"/borrado.html"` en `--paths`, y sumar `borrador pendiente de revisión legal` al `grep -nE` del bloqueo
- Modify: `infra/aws/sitio/index.html`: el párrafo pasa a «Comunicación aumentativa para niñas y niños autistas. Funciona sin conexión y, sin la suscripción, los datos se quedan en el teléfono.», y se añade `<li><a href="borrado.html">Borrar los datos</a></li>`
- Test: `test/padre/legal_nube_test.dart` (casos nuevos)

**Interfaces:**
- Consumes: los plazos y textos de botones de la Tarea 1.
- Produces: `build/sitio-legal/{index,privacidad,terminos,borrado}.html`, que publica la Tarea 6.

- [ ] **Step 1: prueba que falla** (en `legal_nube_test.dart`):

```dart
test('la página de borrado usa los textos de la app y los plazos', () {
  final borrado = File('docs/legal/BORRADO_DE_DATOS.md').readAsStringSync();
  for (final f in ['Borrar todo de la nube', 'Borrar de la nube',
      'Ayudar a mejorar BlueTalk', 'a las 48 horas', '400 días', '90 días',
      'com.limitcodev.bluetalk', 'bluetalk.soporte@gmail.com']) {
    expect(borrado, contains(f), reason: f);
  }
  expect(politicaDePrivacidad, contains('https://limitcodev.github.io/BlueTalk/borrado.html'));
});
```

- [ ] **Step 2:** `timeout 300 flutter test test/padre/legal_nube_test.dart`. Esperado: FAIL (no existe el archivo).
- [ ] **Step 3: escribir `BORRADO_DE_DATOS.md`.** Mismo formato que los otros (`#` título, `##` apartados, cabecera con la versión 1.4.0 y la marca de borrador). Apartados y contenido:
  1. Título `# Cómo borrar los datos de BlueTalk`. Debajo: «App BlueTalk (`com.limitcodev.bluetalk`), de LimitCodev.»
  2. `## Datos del teléfono`: Ajustes de Android, Aplicaciones, BlueTalk, Borrar datos; o desinstalar la app. Así se borra todo lo del teléfono.
  3. `## Datos de la nube (Suscripción Familia)`. Pasos numerados:
     1. Abrir BlueTalk en el teléfono del niño.
     2. Entrar a la zona de adultos y escribir el PIN.
     3. Ir a Control y después a Suscripción Familia.
     4. Tocar «Borrar todo de la nube» y confirmar con «Borrar de la nube».

     Lo que se borra al momento: la ficha de la familia, los resúmenes diarios y la copia de seguridad. Los otros teléfonos dejan de ver los informes y el cupo de 3 teléfonos queda libre.

     Lo que se conserva: los datos del teléfono; los límites de uso del día, que se borran solos a las 48 horas; los registros técnicos, a los 3 días y sin IP; los totales anónimos de los contadores; los registros de pago que guarda Google Play según su política; y la frase de la ligadura que corresponda al paso 1 de la Tarea 1:
     - si se borra o tiene `ttl`: «La huella del token de compra se borra cuando ya no la usa ningún teléfono de la familia.» (con el plazo, si lo tiene);
     - si no: «Se conserva una huella del token de compra, sin el identificador de la familia, para aplicar el límite de 3 teléfonos por pago.» Esta variante se anota también como decisión del dueño.

     Al final: «Borrar la nube no cancela la suscripción. Para cancelarla: app de Google Play, Pagos y suscripciones, Suscripciones, BlueTalk, Cancelar.»
  4. `## Contadores anónimos`: zona de adultos, Control, apagar «Ayudar a mejorar BlueTalk». Se borra el registro del teléfono. Los totales no se pueden borrar porque no se sabe de quién son.
  5. `## Si ya no tienes el teléfono`: los datos se borran solos. La ficha, 90 días después de que termine la suscripción; los resúmenes y la copia, 400 días después de su última subida. Sin el código de familia nadie puede leerlos.
  6. `## Dudas`: `bluetalk.soporte@gmail.com`.
- [ ] **Step 4:** `timeout 300 flutter test test/padre/legal_nube_test.dart`. Esperado: PASS.
- [ ] **Step 5:** `scripts/aws/publicar_legal.sh` (simulación). Esperado:
  - imprime `BLOQUEADO: hay datos de demostración (arriba)…` por la marca de borrador y sigue;
  - crea `build/sitio-legal/borrado.html`;
  - las líneas `[simulación] aws s3 sync …` y `create-invalidation … /borrado.html`;
  - no llama a AWS.
- [ ] **Step 6:** `DE_VERDAD=1 scripts/aws/publicar_legal.sh; echo $?`. Esperado: sale con `1` antes de `salida_pila` (la marca bloquea) y no llama a AWS. Si `aws` no está instalado, `requiere` no corre aquí: el `exit 1` está antes.
- [ ] **Step 7:** abrir `build/sitio-legal/borrado.html` y `privacidad.html` con la herramienta Read. Comprobar que los pasos numerados se ven como lista y que la URL de borrado aparece completa.
- [ ] **Step 8:** commit `DOCS: pagina publica para borrar los datos de la nube`.

### Tarea 3: versión 1.1.0+2, nube en el AAB y verificación del AAB

**Files:**
- Modify: `pubspec.yaml` (`version: 1.1.0+2`)
- Modify: `lib/core/nube/config_nube.dart` (`versionApp = '1.1.0'`; solo si el Plan 6 ya existe)
- Modify: `scripts/build-aab.sh`
- Create: `scripts/verificar-aab.sh` (≤50 líneas)

**Interfaces:**
- Consumes: `ConfigNube.deCompilacion()` del Plan 2, que lee `BLUETALK_NUBE_URL`, `BLUETALK_CDN_URL` y `BLUETALK_GCP_PROYECTO`.
- Produces:
  - `scripts/build-aab.sh` lee esas tres variables del entorno y las pasa como `--dart-define=<NOMBRE>=<valor>`, una por cada variable no vacía.
    - Si hay alguna pero `BLUETALK_NUBE_URL` no empieza por `https://` o `BLUETALK_GCP_PROYECTO` no es un entero > 0: `BLOQUEADO: configuración de la nube incompleta` y `exit 1`, antes de compilar.
    - Imprime `Nube: configurada` o `Nube: no configurada`.
    - Con `BLUETALK_CDN_URL` vacía, solo avisa (`Voces: sin CDN`), porque la app ya lo tolera (`vocesListas`).
    - Los valores no son secretos (dominios y número de proyecto) y pueden salir en pantalla.
  - `scripts/verificar-aab.sh <aab>` (con `CON_NUBE=1` opcional): sale con `0` y la línea `AAB OK` si pasan todas las comprobaciones; si no, imprime `FALLA: <qué>` y sale con `1`. Comprobaciones:
    1. `jarsigner -verify "$AAB"` contiene `jar verified.`
    2. `keytool -printcert -jarfile "$AAB"` imprime la huella SHA-256. Si se da `HUELLA=<sha256>`, debe coincidir.
    3. El AAB es el último compilado: su `sha256sum` es igual al de `build/app/outputs/bundle/playRelease/app-play-release.aab`. Si no, `FALLA: el AAB no es el de este build` (el manifiesto fusionado sería otro).
    4. Manifiesto fusionado: `find build/app/intermediates -path '*playRelease*' -name AndroidManifest.xml | head -1`. Debe contener `android:minSdkVersion="24"`, `android:targetSdkVersion="36"`, y `versionName`/`versionCode` iguales a `version:` de `pubspec.yaml`.
    5. Permisos de la propia AAB: `unzip -p "$AAB" base/manifest/AndroidManifest.xml | strings | grep -o 'android\.permission\.[A-Z_]*\|com\.android\.vending\.BILLING' | sort -u`. Se imprimen siempre.
       - `FALLA` si aparece `AD_ID`, `BIND_VPN_SERVICE`, `FOREGROUND_SERVICE`, `PACKAGE_USAGE_STATS` o `QUERY_ALL_PACKAGES`.
       - Con `CON_NUBE=1`, `FALLA` si falta `INTERNET` o `com.android.vending.BILLING`.
       - `ACCESS_NETWORK_STATE` solo da `AVISO` (spec §10: «salvo que haga falta»).
       - Si la lista sale vacía, `FALLA`. Que `strings` baste para leer el manifiesto en protobuf del AAB es **NO VERIFICADO**: el paso 3 lo confirma.
    6. `unzip -l` muestra `base/lib/arm64-v8a/`.
    7. 16 KB: se extrae `base/lib/*/*.so` a un `mktemp -d`. En cada `.so`, toda alineación de `readelf -lW` en las filas `LOAD` debe ser ≥ `0x4000`.

- [ ] **Step 1: prueba en rojo con el AAB que ya existe.** Ejecutar `CON_NUBE=1 scripts/verificar-aab.sh dist/BlueTalk-1.0.0+1.aab`. Es el AAB sin nube del coordinador, y debe ser el último build en `build/`.
  - Esperado: `FALLA: falta INTERNET` y salida `1`.
  - Si el script aún no existe, el «rojo» es `No such file`.
- [ ] **Step 2:** escribir `verificar-aab.sh` y el cambio de `build-aab.sh`. Mismos `set -euo pipefail` y `cd "$(dirname "$0")/.."` que `build-aab.sh`.
- [ ] **Step 3: verde con el mismo AAB.** `scripts/verificar-aab.sh dist/BlueTalk-1.0.0+1.aab`. Esperado: `AAB OK`, con los permisos listados y sin `INTERNET`. Anotar en el informe la huella SHA-256: es la `HUELLA` que deben repetir todas las subidas.
- [ ] **Step 4: el bloqueo de configuración a medias.**
  - `BLUETALK_NUBE_URL=http://x scripts/build-aab.sh; echo $?`. Esperado: `BLOQUEADO: configuración de la nube incompleta` y `1`, sin compilar.
  - Lo mismo con `BLUETALK_NUBE_URL=https://x` y sin `BLUETALK_GCP_PROYECTO`.
- [ ] **Step 5: subir la versión.** `pubspec.yaml` pasa a `version: 1.1.0+2` y `versionApp` a `'1.1.0'`.
  - Ejecutar `timeout 300 flutter test test/core/nube/version_app_test.dart`. Esperado: PASS.
  - Si el Plan 6 aún no existe, anotar «versionApp pendiente del Plan 6». **Aviso al ejecutor del Plan 6:** su `versionApp` debe ser igual al `pubspec.yaml` de ese momento, no `'0.1.0'`.
- [ ] **Step 6: `directa` sin `BILLING`.**
  - `timeout 1800 scripts/gradle-limite.sh processDirectaReleaseMainManifest`. El nombre de la tarea de Gradle es **NO VERIFICADO**: si no existe, se busca con `scripts/gradle-limite.sh tasks --all | grep -i directaRelease.*Manifest`.
  - Después: `grep -c "vending.BILLING" $(find build/app/intermediates -path '*directaRelease*' -name AndroidManifest.xml | head -1)`. Esperado: `0`.
- [ ] **Step 7:** `timeout 600 flutter analyze` y `timeout 1200 flutter test`. Esperado: 0 problemas y todo verde.
- [ ] **Step 8:** commit `CHORE: version 1.1.0+2, nube en el AAB y verificacion del AAB`.

### Tarea 4: capturas de Play sin la cinta DEBUG, con la pantalla de la suscripción, y ficha

**Files:**
- Modify: `lib/app/app.dart`: `debugShowCheckedModeBanner: false` en `MaterialApp.router`, una línea; solo cambia los builds de depuración
- Create: `integration_test/capturas_play_test.dart` (≤100 líneas)
- Modify: `docs/play/ficha.md`: sección PRIVACIDAD de la descripción completa, «Novedades», la lista de capturas y su estado
- Modify, solo con el OK del dueño: `docs/play/capturas/telefono/*.png`. Las 6 de hoy se sustituyen por las 8 nuevas; las viejas quedan en el historial de git y en `telefono-2026-11-09/`.

**Interfaces:**
- Consumes:
  - `BlueTalkApp`, `routerProvider`, `sharedPreferencesProvider`, `initialProfileProvider`, `GuiaController.claveVista`, `CalmModeController.prefKey` y `phraseProvider` (ya existen).
  - Del Plan 2: `nubeConfiguradaProvider`.
  - Del Plan 3: `familiaProvider`, `FamiliaController`, `EstadoFamilia.sinSuscripcion`, `OfertaFamilia` y `FamiliaScreen`.
  - `test_driver/capturas_driver.dart`, que guarda en `docs/informes/capturas/<nombre>.png`.
- Produces: `docs/informes/capturas/play-01-inicio.png` … `play-08-suscripcion.png`.

Capturas, en este orden (máximo de Play: 8 de teléfono):

| Nombre | Pantalla | Cómo |
|---|---|---|
| `play-01-inicio` | Menú `/inicio` con «¡Hola, Sol! 👋» | arranque normal |
| `play-02-comunicar` | `/home/comunicar` con 2 pictogramas en la barra | `tester.tap(find.byType(PictoTile).at(0))` y `.at(1)` |
| `play-03-rutinas` | `/home/rutinas` | `go` |
| `play-04-aprender` | `/home/aprender` | `go` |
| `play-05-calma` | Menú en modo calma | `CalmModeController.prefKey: true` |
| `play-06-ajustes` | `/home/ajustes` | `go` |
| `play-07-padre` | `/padre`: pantalla del PIN, sin datos | `padre_legal_aceptacion` con `versionLegal`, para no caer en la pantalla legal |
| `play-08-suscripcion` | `FamiliaScreen` en `sinSuscripcion` | `Navigator.of(tester.element(find.byType(InicioScreen))).push(MaterialPageRoute(builder: (_) => const FamiliaScreen()))` |

- [ ] **Step 1: prueba que falla.** En `capturas_play_test.dart`:
  - Arrancar la app como `_app` de `menu_capturas_test.dart`, más dos overrides:
    - `nubeConfiguradaProvider.overrideWithValue(true)`;
    - `familiaProvider.overrideWith(_FamiliaFija.new)`. `_FamiliaFija extends FamiliaController` devuelve `EstadoFamilia.sinSuscripcion` en `build()`. Su `oferta()` devuelve `(precio: _precio, conPrueba: true)` si `const _precio = String.fromEnvironment('PRECIO_CAPTURA')` no está vacío, y `null` si lo está.
  - En cada pantalla, antes de `takeScreenshot`: `expect(find.byType(CheckedModeBanner), findsNothing)` (sin la cinta DEBUG). Además:
    - en `play-01-inicio`: `expect(find.text('¡Hola, Sol! 👋'), findsOneWidget)`;
    - en `play-02-comunicar`: `expect(container.read(phraseProvider).length, 2)`;
    - en `play-08-suscripcion`: `expect(find.text('Suscripción Familia'), findsWidgets)`.
- [ ] **Step 2:** arrancar el emulador `bluetalk_gama_baja` y ejecutar:
  - `timeout 1800 flutter drive --flavor play --driver=test_driver/capturas_driver.dart --target=integration_test/capturas_play_test.dart`
  - Esperado: FAIL en el primer `CheckedModeBanner` (todavía hay cinta).
- [ ] **Step 3:** añadir `debugShowCheckedModeBanner: false` a `lib/app/app.dart`. Comprobar `wc -l lib/app/app.dart`: debe dar ≤100.
- [ ] **Step 4:** repetir el paso 2, con `--dart-define=PRECIO_CAPTURA=<precio>` solo si el dueño ya fijó el precio. Esperado: PASS y 8 PNG nuevos.
- [ ] **Step 5:** abrir cada PNG con la herramienta Read. Comprobar:
  - sin cinta;
  - sin apodo real, nombres, caras ni notificaciones personales;
  - el modo calma se ve en grises;
  - la barra de estado sin datos identificables;
  - `play-08` sin precio inventado.

  Las de menos de 1080 px de lado valen para Play, pero no para las promociones (**NO VERIFICADO** el tamaño del AVD).
- [ ] **Step 6: ficha.** En la descripción completa de `docs/play/ficha.md`:
  - PRIVACIDAD:
    - «Sin anuncios y sin SDK de analítica de terceros.»
    - «Comunicar funciona sin internet y sin cuentas.»
    - «Sin la suscripción, los datos del menor se quedan en el dispositivo.»
    - «Con la Suscripción Familia, los informes y la copia viajan cifrados de extremo a extremo.»
    - La URL pasa de `[URL pendiente]` a `https://limitcodev.github.io/BlueTalk/privacidad.html`.
  - Bloque nuevo, SUSCRIPCIÓN FAMILIA (OPCIONAL), con las 3 viñetas de `FamiliaScreen` (Plan 3) y «Los primeros 7 días son gratis cuando Google Play ofrece la prueba.»
  - «Novedades 1.1.0»: «Suscripción Familia opcional: voces naturales, informes en otro teléfono y copia de seguridad cifrada. Comunicar sigue gratis.»
  - Comprobar con `wc -m` que la descripción completa no pasa de 4.000 caracteres y las novedades de 500, y anotar los recuentos en la tabla de la ficha.
- [ ] **Step 7: OK del dueño.** Enseñarle los 8 PNG (rutas en `docs/informes/capturas/`) y la ficha, y pedirle el OK **archivo por archivo** (D-2). Solo con ese OK:
  - copiar las aprobadas a `docs/play/capturas/telefono/` con sus mismos nombres;
  - borrar ahí las 6 viejas con `git rm`.

  Lo no aprobado se anota.
- [ ] **Step 8:** `timeout 600 flutter analyze` y `timeout 1200 flutter test`. Esperado: verde.
- [ ] **Step 9:** commit `DOCS: capturas de Play sin cinta DEBUG y ficha con la suscripcion`.

### Tarea 5: despliegue real del servidor (con el OK del dueño)

**Files:** ninguno del repo. La salida se anota en el informe de la Tarea 7.

**Interfaces:**
- Consumes:
  - `scripts/aws/desplegar_cdn.sh` (existe);
  - `scripts/aws/desplegar_api.sh` (Plan 1, Tarea 9);
  - `scripts/aws/publicar_voces.sh` (Plan 5).

  Todos simulan sin `DE_VERDAD=1`.
- Produces: `UrlApi` (pila `bluetalk-api`) y `UrlBase` (pila `bluetalk-cdn`). Son `BLUETALK_NUBE_URL` y `BLUETALK_CDN_URL` en la Tarea 6.

**Antes, solo el dueño:**
1. Cuenta de AWS con MFA, y el perfil `bluetalk-admin` configurado por él (`aws configure --profile bluetalk-admin`).
2. Aumento de la concurrencia de Lambda a **≥110** en Service Quotas (revisión 9-dic: antes decía ≥50). AWS siempre deja 100 de concurrencia sin reservar, así que reservar 10 exige un total de al menos 110 (**NO VERIFICADO** en la cuenta del dueño; si la consola acepta la reserva con menos, anotarlo). Sin él, `ReservedConcurrentExecutions: 10` falla en una cuenta nueva.
3. Proyecto de Google Cloud vinculado a Play, con las API Android Publisher y Play Integrity, y la cuenta de servicio con su JSON en SSM `/bluetalk/google-cuenta-servicio` (`SecureString`). El JSON nunca pasa por el chat.
4. El OK escrito para desplegar, con su correo de alarmas.

- [ ] **Step 1:** las tres simulaciones. Esperado: líneas `[simulación] …` y ninguna llamada a AWS.
  - `scripts/aws/desplegar_cdn.sh`
  - `scripts/aws/desplegar_api.sh <correo>`
  - `scripts/aws/publicar_voces.sh <voz>`, con la voz que elija el dueño.

  Enseñar las salidas al dueño.
- [ ] **Step 2: con el OK**, `export AWS_PROFILE=bluetalk-admin` y, en este orden:
  1. `DE_VERDAD=1 scripts/aws/desplegar_cdn.sh <correo>`
  2. `DE_VERDAD=1 scripts/aws/desplegar_api.sh <correo>`
  3. `DE_VERDAD=1 scripts/aws/publicar_voces.sh <voz>`

  Esperado: las pilas en `CREATE_COMPLETE` o `UPDATE_COMPLETE`.
- [ ] **Step 3: solo el dueño.** En la consola de CloudFront, elegir el plan **Free** de tarifa plana para las dos distribuciones, y confirmar el presupuesto de 10 USD y su correo de aviso.
- [ ] **Step 4: humo, sin datos.** `U=$(aws cloudformation describe-stacks --stack-name bluetalk-api --query "Stacks[0].Outputs[?OutputKey=='UrlApi'].OutputValue" --output text)` y luego:
  - `curl -s -o /dev/null -w '%{http_code}\n' "$U/v1/dias?desde=2026-11-01"`. Esperado: `401`.
  - `curl -s -o /dev/null -w '%{http_code}\n' -X DELETE "$U/v1/familia"`. Esperado: `401`.
  - `curl -s -o /dev/null -w '%{http_code}\n' "$U/v1/nada"`. Esperado: `403`, del WAF.
  - La Function URL directa (`aws lambda get-function-url-config`) da `403`.
- [ ] **Step 4b (revisión 9-dic): humo con una familia sintética, esperando `200`, `204` y `402`.** Los `401` de arriba no prueban que `X-BT-Auth` llegue a la Lambda ni que OAC acepte los `PUT` y `POST` firmados. Usa las credenciales **sintéticas** del Apéndice A del Plan 2 (nunca las de una familia real) y se borra al final. Con el OK del dueño, porque escribe en la tabla real y hace una llamada real a Android Publisher con un token de compra falso.
  1. Variables:

     ```bash
     T=$(aws cloudformation describe-stack-resource --stack-name bluetalk-api --logical-resource-id Tabla --query StackResourceDetail.PhysicalResourceId --output text)
     FID=fu7wu6tv3pzmf6yuhhqlkatvtm
     AUTH="BT1 $FID.TAseB0v7lXm94Ga1quD5h_dkA6yzOCDazG0UmXcyhWQ"
     AHORA=$(date +%s); HOY=$(date -u +%F)
     B="{\"dias\":[{\"d\":\"$HOY\",\"b\":\"AQID\"}]}"
     SHA=$(printf %s "$B" | sha256sum | cut -d' ' -f1)
     ```
  2. Sembrar la familia, vigente 1 hora (`wh` del Apéndice A en base64):

     ```bash
     aws dynamodb put-item --table-name "$T" --item "{\"pk\":{\"S\":\"F#$FID\"},\"sk\":{\"S\":\"META\"},\"wh\":{\"B\":\"YP7Gg9WZinwMWy4fngCPpQCMJIfyWW9LjOJTNdtv+O8=\"},\"tok\":{\"S\":\"humo-sintetico\"},\"hasta\":{\"N\":\"$((AHORA+3600))\"},\"fin\":{\"N\":\"$((AHORA+3600))\"},\"ttl\":{\"N\":\"$((AHORA+86400))\"}}"
     ```
  3. `curl -s -o /dev/null -w '%{http_code}\n' -H "X-BT-Auth: $AUTH" "$U/v1/dias?desde=$HOY"`. Esperado: `200`. Si da `401`, CloudFront no reenvía `X-BT-Auth`: parar.
  4. `curl -s -o /dev/null -w '%{http_code}\n' -X PUT -H "X-BT-Auth: $AUTH" -H 'content-type: application/json' -H "x-amz-content-sha256: $SHA" --data-binary "$B" "$U/v1/dias"`. Esperado: `204`.
  5. El mismo `PUT` sin la cabecera `x-amz-content-sha256`. Esperado: **no** `204` (probablemente `403` de OAC; **NO VERIFICADO**: anotar el código real).
  6. Dejar la familia vencida hace 31 días y comprobar el `402`:

     ```bash
     aws dynamodb update-item --table-name "$T" --key "{\"pk\":{\"S\":\"F#$FID\"},\"sk\":{\"S\":\"META\"}}" --update-expression 'SET hasta = :v, fin = :v' --expression-attribute-values "{\":v\":{\"N\":\"$((AHORA-2678400))\"}}"
     ```

     Repetir el `PUT` del punto 4. Esperado: `402` (Google no conoce `humo-sintetico`). Un `500` indica que falla la cuenta de servicio de Google: mirar el log de la Lambda (solo dice la operación y el estado HTTP). Después, el `GET` del punto 3. Esperado: `402` (pasaron los 30 días de lectura). Este segundo `402` sale de la caché negativa (Plan 1, Tarea 7b), sin volver a llamar a Google.
  7. Limpiar: `curl -s -o /dev/null -w '%{http_code}\n' -X DELETE -H "X-BT-Auth: $AUTH" "$U/v1/familia"`. Esperado: `204`. Luego el `GET` del punto 3 da `401`.
- [ ] **Step 5:** anotar las dos URL y el número del proyecto de Google Cloud (lo da el dueño) para la Tarea 6. Las diferencias con lo esperado se anotan.

### Tarea 6: AAB 1.1.0+2 firmado y verificado, y web legal publicada

**Files:**
- Ninguno en `main` ni en esta rama.
- En la rama `gh-pages`, solo con OK: `privacidad.html`, `terminos.html`, `index.html`, `estilo.css` y `borrado.html` (nuevo).

**Interfaces:**
- Consumes: Tareas 1–5 y los Planes 2–6 en verde.

- [ ] **Step 1: compilar.**
  - `BLUETALK_NUBE_URL=<UrlApi> BLUETALK_CDN_URL=<UrlBase> BLUETALK_GCP_PROYECTO=<número> ./scripts/build-aab.sh`
  - Esperado: `Nube: configurada` y `AAB: dist/BlueTalk-1.1.0+2.aab`.
  - Si dice `BLOQUEADO: el keystore no existe`, lo ejecuta el controlador o el dueño en una terminal normal, con las mismas variables.
- [ ] **Step 2: verificar.**
  - `CON_NUBE=1 HUELLA=<la de la Tarea 3, paso 3> scripts/verificar-aab.sh dist/BlueTalk-1.1.0+2.aab`
  - Esperado: `AAB OK`, con `INTERNET` y `com.android.vending.BILLING` en la lista y con `versionCode 2`.
- [ ] **Step 3:** guardar fuera del repo, junto al keystore (lo hace el dueño): `dist/simbolos/1.1.0+2/` y `build/app/outputs/mapping/playRelease/mapping.txt`. Recordarle la **copia de seguridad del keystore nuevo**: sin él, no se puede subir ninguna actualización.
- [ ] **Step 4: aprobación legal (solo el dueño).**
  - El dueño y su abogado revisan los tres `.md`.
  - Puntos que el abogado tiene que mirar, **NO VERIFICADOS**:
    - la inscripción del banco de datos ante la Autoridad Nacional de Protección de Datos Personales;
    - el flujo transfronterizo a EE. UU.;
    - las razones sociales de los proveedores;
    - el plazo «sin plazo» de los totales anónimos;
    - la ley aplicable de §16 de los términos y la de cada país de venta.
  - Con su OK, el ejecutor quita la línea `**Estado:** borrador…` de los tres `.md` y del espejo, y pone la fecha de publicación en la cabecera, en el pie y en `fechaEfectivaLegal`.
  - Pasa `timeout 1200 flutter test`, hace el commit `DOCS: textos legales 1.4.0 aprobados` y repite los pasos 1 y 2: el AAB debe llevar el texto aprobado.
- [ ] **Step 5: generar la web.** `scripts/aws/publicar_legal.sh` (simulación). Esperado: no aparece `BLOQUEADO`, y `grep -l "borrador pendiente" build/sitio-legal/*.html` no imprime nada.
- [ ] **Step 6: publicar en GitHub Pages, con el OK del dueño.** Igual que `scripts/publicar-beta.sh`, sin worktree y sin push forzado:

```bash
rm -rf build/gh-pages-legal
git clone -q --depth 1 -b gh-pages https://github.com/LimitCodev/BlueTalk.git build/gh-pages-legal
cp build/sitio-legal/*.html build/sitio-legal/estilo.css build/gh-pages-legal/
git -C build/gh-pages-legal add -A
git -C build/gh-pages-legal commit -q -m "DOCS: web legal 1.4.0 y pagina de borrado"
git -C build/gh-pages-legal push -q origin gh-pages
```

- [ ] **Step 7:** a los 2 minutos, `curl -s https://limitcodev.github.io/BlueTalk/borrado.html | grep -c "Borrar todo de la nube"` y `curl -s https://limitcodev.github.io/BlueTalk/privacidad.html | grep -c "1.4.0"`. Esperado: ≥1 en los dos.

### Tarea 7: Play Console (agente con navegador y dueño) y evidencia

**Files:**
- Modify: `docs/play/lanzamiento.md`: sección nueva `## Versión 1.1.0 con la Suscripción Familia`, con la lista de abajo
- Modify: `dudas_playstore_bluetalk.md`: D-1, el pendiente del borrado pasa a resuelto con la URL y la fecha; D-2 pasa a «hecha» con los archivos aprobados
- Create: `docs/informes/plan7-publicacion-evidencia.md`

**Interfaces:**
- Consumes: el AAB de la Tarea 6, la web publicada y las capturas aprobadas.

Lista, en orden. **[Agente]** se hace con el navegador (skill `claude-in-chrome`, pestaña nueva) y con el OK del dueño en la sesión para cada bloque. **[Dueño]** solo lo puede hacer él.

1. **[Dueño]** Perfil de pagos verificado. Precio y países decididos. Correos de los testers con licencia, que son adultos.
2. **[Agente]** Prueba interna, versión nueva: subir `dist/BlueTalk-1.1.0+2.aab`, con notas «Suscripción Familia (prueba interna)». Guardar sin lanzar.
   - Play Console solo deja crear suscripciones si la app tiene un AAB con `BILLING`; el `1.0.0+1` no lo tiene (**NO VERIFICADO** en la consola de hoy).
3. **[Dueño]** Pulsar «Iniciar el lanzamiento» de la prueba interna.
4. **[Agente]** Monetizar, Productos, Suscripciones, Crear:
   - ID `bluetalk_familia` y nombre «Suscripción Familia».
   - Plan base con ID `mensual`: renovación automática, 1 mes, el precio y los países del dueño. Activarlo.
   - Oferta con ID `prueba-7-dias`: elegibilidad «Adquisición de clientes nuevos», fase de prueba gratuita de 7 días. Activarla.
   - Si `TiendaPlay` (Plan 3) elige el plan o la oferta por ID, usar los del código y anotarlos.
5. **[Agente]** Configuración, Prueba de licencias: añadir las cuentas que dio el dueño, con la respuesta «RESPOND_NORMALLY».
6. **[Dueño + agente]** En un teléfono físico de gama baja, instalar desde el enlace de prueba interna y, con una cuenta de licencia (sin cobro):
   1. comprobar que comunicar funciona sin red;
   2. volver a aceptar los textos 1.4.0;
   3. suscribirse con la prueba de 7 días: el estado pasa a «La suscripción está activa en este teléfono.»;
   4. al día siguiente, comprobar que subió;
   5. vincular un segundo teléfono como lector;
   6. «Borrar todo de la nube»: el lector deja de ver los informes.
   7. (revisión 9-dic) **Sin red:** con la suscripción activa y las voces descargadas, poner el modo avión, cerrar BlueTalk del todo y abrirla. Las voces naturales deben seguir sonando (el «premium» recordado 3 días del Plan 3, Tarea 3). Anotar qué devolvió `restorePurchases()` sin red (lote vacío, la caché de Play o nada hasta los 5 s): hasta esta prueba es **NO VERIFICADO**.
   8. (revisión 9-dic) **Compra informada:** antes de suscribirse, la pantalla muestra la renovación automática, el precio que da Play y cuándo empieza el cobro; y `Gestionar o cancelar en Google Play` abre Suscripciones de Play. Todo esto solo se alcanza tras el PIN.

   Lo que no se pueda probar queda **NO VERIFICADO**.
7. **[Agente]** Contenido de la app, Seguridad de los datos: abrir el formulario guardado y comprobar cada fila del «Contrato con Seguridad de los datos» de este plan.
   - Responder la pregunta del borrado con «Sí» y la URL `https://limitcodev.github.io/BlueTalk/borrado.html`.
   - Guardar.
8. **[Agente]** Contenido de la app, Acceso a la app: añadir «El PIN del adulto se crea en el primer uso. La suscripción está en Modo padre, Control, Suscripción Familia, después del PIN.»
9. **[Agente]** Ficha principal:
   - pegar los textos de `docs/play/ficha.md`;
   - subir solo las capturas aprobadas, en el orden `play-01` … `play-08`;
   - comprobar que la URL de la política sigue siendo `…/privacidad.html`.
10. **[Agente]** Prueba cerrada: en la **misma pista** donde está el `1.0.0+1`, crear una versión con el `1.1.0+2`. Actualizar la versión no reinicia los 14 días (`solo-el-dueno-2026-11-26.md` §2). Guardar sin lanzar.
11. **[Dueño]** Lanzar la prueba cerrada, enviar los cambios a revisión y, cumplidos los 14 días con 12 o más testers, responder el formulario de acceso a producción.

- [ ] **Step 1:** escribir la sección de `lanzamiento.md` con la lista de arriba.
- [ ] **Step 2:** ejecutar los puntos **[Agente]** en orden, cada uno tras el OK del dueño, con una captura de pantalla de la consola al guardar (en `docs/informes/capturas/plan7-consola-NN.png`, sin datos personales). Si la consola pide algo que el plan no prevé, parar y preguntar.
- [ ] **Step 3:** actualizar D-1 y D-2 en `dudas_playstore_bluetalk.md`.
- [ ] **Step 4:** escribir `docs/informes/plan7-publicacion-evidencia.md`. Debe incluir:
  - comandos y salidas resumidas;
  - huella del AAB;
  - permisos listados;
  - número de pruebas de `flutter test`;
  - URL publicadas;
  - capturas aprobadas.

  Quedan **NO VERIFICADOS**, como mínimo:
  - la revisión de Google;
  - el reembolso automático a los 3 días;
  - (revisión 9-dic) si el punto 7 no se pudo hacer, el comportamiento de `restorePurchases()` sin red;
  - (revisión 9-dic) que la `AWS::SNS::TopicPolicy` deja publicar a Budgets (Plan 1, Tarea 9), mientras no salte un aviso real;
  - la alineación de 16 KB en un dispositivo de 16 KB;
  - el tamaño de las capturas para promociones.
- [ ] **Step 5:** `timeout 600 flutter analyze` y `timeout 1200 flutter test`. Esperado: verde.
- [ ] **Step 6:** commit `DOCS: pasos de Play Console y evidencia del plan 7`.

## Depende del dueño

- Copia de seguridad del keystore nuevo (`~/keystores/bluetalk-release.keystore`) y de `android/key.properties`, fuera de esta máquina.
- Cuenta de AWS, aumento de la concurrencia de Lambda (a ≥110; revisión 9-dic), JSON de la cuenta de servicio en SSM, plan Free de CloudFront y OK para desplegar (Tarea 5), también para la prueba de humo con la familia sintética (Tarea 5, paso 4b).
- Perfil de pagos, precio y países de `bluetalk_familia`, y cuentas de prueba con licencia.
- Revisión legal y aprobación de los tres textos. Quitar la marca de borrador es su decisión.
- Si la ligadura del token no se borra (Tarea 2), decidir si basta con la frase o si se cambia el servidor.
- Si «todo a los 90 días» de la spec debe valer también para los días y la copia (hoy son 400 días), es un cambio del Plan 1.
- OK, archivo por archivo, de las capturas y de cada bloque de Play Console. Lanzar las pruebas, enviar a revisión y pedir producción.
