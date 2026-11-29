# Vacíos de lógica de negocio para el MVP

Fecha: 28/11/2026. Revisión del código en `main` (`3684e7b`).

Este informe continúa [`plan-de-solucion-vacios.md`](./plan-de-solucion-vacios.md) (septiembre). Desde
entonces se cerró casi toda la Ola 0, 1 y 2 de ese plan, y el modelo de negocio cambió: **el cliente ya
no paga nada y el técnico compra créditos** (migración `0016`). Este documento no repite lo resuelto.
Solo recoge lo que **sigue abierto** o lo que **apareció con el nuevo modelo**, ordenado por lo que
impide lanzar.

Todo hallazgo se verificó leyendo el código y cita `archivo:línea`. No se ejecutó la app ni el backend.

## Estado de implementación

### ✅ Semana 1 (aplicada y probada)

| Ítem | Qué se hizo | Verificación |
|---|---|---|
| **MVP-04** | No se pueden crear trabajos `project` (`ProjectsUnavailable`, 400). La migración `0019` cancela los proyectos abiertos. `/providers` devuelve `teams: []` para no romper builds viejas de la app. En Flutter se quitaron el selector Puntual/Proyectos, las pantallas de cotización de proyecto y de comisión, y el modelo `TechTeam` | `tests/mvp_launch_gates.rs` (2 pruebas). La migración se probó a mano sobre una base con proyectos abiertos y terminados |
| **MVP-05** | Aceptar un directo exige `is_verified` (`TechnicianNotVerified`, 403); rechazarlo sigue permitido. Crear un directo hacia un técnico sin verificar o inexistente responde `TechnicianUnavailable` (409), y antes eso era un 500 por la FK. `/providers` lista solo técnicos verificados. Los créditos de bienvenida se otorgan en la primera lectura del monedero **después** de la verificación, y "Mis créditos" lo explica | `tests/mvp_launch_gates.rs` (7 pruebas) |
| **MVP-20/21** | `CercaSeedData` quedó como catálogo sin personas ni dinero (oficios, documentos, pasos, días). Se borraron los técnicos, equipos, ofertas, comisiones, direcciones e historial de demostración. El estado del prototipo (`CercaState`) se redujo a lo que usan las pantallas, entre otras cosas quitando los documentos que arrancaban como "subidos" y el pago simulado | `test/cerca_format_test.dart` falla si el catálogo vuelve a tener precios o proveedores |

Suites: backend 170 → **179** pruebas, Flutter 25 → **24** (se quitaron 4 pruebas de los precios
semilla que ya no existen y se agregaron 3). `flutter analyze` sin avisos y clippy sin avisos nuevos.

### ✅ Semana 2 (aplicada y probada): zona por distrito

Se tomó la decisión n.º 8: **distritos** para el MVP. El catálogo está en `backend/src/shared/catalog.rs`
(43 distritos de Lima Metropolitana y 7 del Callao) y la app tiene la misma lista en `CercaSeedData`.

| Ítem | Qué se hizo | Verificación |
|---|---|---|
| **MVP-02** | La migración `0020` agrega `districts[]` al perfil del técnico, `district` a la dirección y `category` y `district` al trabajo. `POST /jobs` exige especialidad y distrito del catálogo en directos y licitaciones (422 si faltan o no existen). `/providers?district=` lista solo a quienes atienden ese distrito. Se retiraron `distance`, `pin_top` y `pin_left` de la API y de la app: el mapa del Home ya no muestra pines inventados, solo la ubicación del usuario. El técnico elige sus distritos en "Mi perfil" (reemplaza el radio en km, que ninguna consulta usaba); la dirección detecta el distrito desde el mapa | `tests/category_and_district.rs` (14 pruebas) y `test/district_test.dart`, que además compara la lista de la app con la del backend |
| **MVP-03** | El feed de licitaciones filtra por `category = ANY(categorías)` y `district = ANY(distritos)` del técnico. `submit_offer` aplica la misma regla en el servidor (`OutsideTechnicianArea`, 403) y no reserva crédito. La oferta abierta muestra el distrito, pero no la dirección (GAP-18 sigue cerrado) | Mismas pruebas |

Suites: backend 179 → **196** pruebas, Flutter 24 → **35**. `flutter analyze` sin avisos y clippy sin
avisos nuevos.

Decisiones y límites de esta entrega:

- **Trabajos antiguos.** Los creados antes de la `0020` no tienen categoría ni distrito; el feed los trata
  como abiertos a todos (no hay con qué filtrarlos) y vencen solos en 14 días.
- **Técnicos ya registrados** quedan con `districts = {}` y no ven licitaciones hasta guardar su perfil.
  `save_profile` exige al menos un distrito.
- **Directos.** Se guarda el distrito, pero no se exige que el técnico lo atienda: el cliente puede conocer
  a alguien que va más lejos. La app avisa cuando el distrito no está en la lista del técnico.
- **Pendiente de limpieza.** `coverage_km` se sigue aceptando y guardando sin uso, y las columnas
  `distance`, `pin_top` y `pin_left` siguen en la tabla (con valor por defecto) hasta una migración de
  limpieza.

### ✅ Semana 3 (aplicada y probada): notificaciones push y teléfono del técnico

| Ítem | Qué se hizo | Verificación |
|---|---|---|
| **MVP-01** | Nuevo módulo `notifications`: tabla `device_tokens` (migración `0021`), `POST/DELETE /me/devices` y un `Notifier` que envía por FCM (API HTTP v1, cuenta de servicio) en segundo plano, sin demorar la respuesta. Avisa al otro participante en los 6 eventos: solicitud directa recibida, aceptada o rechazada, oferta recibida, oferta elegida, mensaje nuevo y trabajo cancelado. Un token que FCM declara inválido se borra; máximo 5 dispositivos por cuenta; un token pasa a la última cuenta que inicia sesión en ese teléfono. En la app: registro al iniciar sesión, baja al cerrarla, aviso en primer plano y apertura de la pantalla correcta al tocar la notificación | `tests/push_notifications.rs` (17 pruebas) y `test/push_notifications_test.dart`, que comprueba que cada tipo que envía el backend abre una pantalla |
| **Decisión 11** | El técnico debe dar su celular al guardar el perfil (se normaliza a `+51` y 9 dígitos). Nunca aparece en `/providers`; solo lo ve el cliente de un trabajo **activo**, con botones "Llamar" y "WhatsApp" en el seguimiento | Mismas pruebas |

Suites: backend 196 → **221** pruebas, Flutter 35 → **41**. `flutter analyze` sin avisos y clippy sin
avisos nuevos.

Decisiones y límites de esta entrega:

- **Falta configurar Firebase** (ver `DEPLOYMENT_PENDING.md`, paso 4). Sin `FCM_SERVICE_ACCOUNT_JSON` el
  backend no envía nada; sin las variables `FIREBASE_*` la app compila igual, pero con push apagado.
- **Token clásico de FCM**, no el FID que propone firebase_messaging 17: los envíos a un FID de Android se
  reportaron fallando con `404 UNREGISTERED` (flutterfire#19017), y el backend lee esa respuesta como "app
  desinstalada".
- **Técnicos ya registrados** deben volver a guardar su perfil con el celular.
- **Cancelar una licitación** solo avisa al técnico asignado, no a todos los que ofertaron.
- **Solo Android.** iOS necesitaría la llave APNs en Firebase.

### ✅ Semana 4 (aplicada y probada): ciclo de vida del trabajo

| Ítem | Qué se hizo | Verificación |
|---|---|---|
| **MVP-09** | `POST /jobs/{id}/withdraw` con motivo obligatorio, solo para el técnico asignado a un trabajo activo. Una licitación vuelve a `pending` con las demás ofertas (la del técnico que se retira se borra y no puede volver a ofertar); un directo se cancela. **El crédito no se reembolsa.** Cada retiro queda en `job_withdrawals` y el perfil muestra "Trabajos dejados". Se avisa al cliente por push | `tests/job_lifecycle_gaps.rs` |
| **MVP-11** | Un proceso en segundo plano revisa cada 10 minutos: licitaciones sin elegir a los 14 días, directos sin respuesta a las 48 h y trabajos activos sin avance a los 7 días (con recordatorio al técnico a los 5). Quedan cancelados con un motivo que el cliente ve, sin mover créditos, y se avisa por push | Mismas pruebas (el barrido se llama con una fecha) |
| **MVP-12** | Aceptar un directo exige precio y hora de llegada, como una oferta. Elegir una oferta también guarda su hora (`agreed_eta`). El cliente ve ambos en el seguimiento | Mismas pruebas |
| **MVP-14** | Con menos de 3 reseñas el técnico es `is_new`: la app muestra "Nuevo" en vez del 5.0 en el Home, el perfil y las ofertas, y `/providers` lista primero a los establecidos | Mismas pruebas y `test/job_lifecycle_test.dart` |

Suites: backend 221 → **235** pruebas, Flutter 41 → **45**. `flutter analyze` sin avisos y clippy sin
avisos nuevos.

Decisiones y límites de esta entrega:

- **Libro mayor por trabajo y técnico.** La migración `0022` cambia los índices únicos de `job_won` y
  `refund` a `(job_request_id, technician_profile_id)`. Con el índice anterior, una licitación que vuelve a
  abrirse se la llevaba gratis el segundo ganador, y un reembolso posterior le devolvía el crédito al
  técnico que se fue.
- **Sigue sin decidirse** si un técnico que no se presenta recupera su crédito cuando el cliente cancela en
  el paso 0 (prueba 8 de la lista). Hoy lo recupera; con el retiro ya hay una salida honesta para el técnico,
  pero la regla sigue siendo de negocio.
- **Ventanas fijas en código** (`backend/src/features/job/domain/expiry.rs`): 48 h para directos, aviso a los
  5 días y cierre a los 7 para activos sin avance.
- **Una sola máquina.** Con dos o más, cada una correría el barrido; no daña datos (los UPDATE son
  condicionales), pero cada aviso llegaría duplicado.

### ✅ Semana 5 (aplicada y probada): requisitos de tienda y legales

| Ítem | Qué se hizo | Verificación |
|---|---|---|
| **Eliminar cuenta** | `DELETE /me` con la palabra `ELIMINAR`, desde "Tu cuenta" en la app y explicado en la página pública `/eliminar-cuenta` (la URL que pide Google Play). Se rechaza con trabajos en curso. En una transacción: se borran nombre, correo, contraseña, celular, direcciones, métodos de pago, dispositivos, vínculo con Google, ubicaciones, la dirección de sus trabajos y el texto de sus mensajes; se cancelan sus solicitudes pendientes y sus ofertas abiertas; los documentos de identidad se borran también del bucket. Se conservan, sin datos personales, los trabajos, las calificaciones y el libro de créditos | `tests/account_and_legal.rs` |
| **Sesiones** | El JWT ahora lleva `iat` y el middleware revisa la cuenta en cada request: una cuenta eliminada o con la contraseña cambiada ya no acepta tokens anteriores. Antes un token servía sus 7 días pasara lo que pasara (MVP-22, en parte) | Mismas pruebas |
| **Recuperar contraseña** | "¿Olvidaste tu contraseña?": código de 6 dígitos por correo, 15 minutos, 5 intentos, solo vale el último y uno por minuto. Responde igual exista o no la cuenta. Cambiar la contraseña cierra las sesiones anteriores y da el correo por verificado | Mismas pruebas y `test/account_test.dart` |
| **Verificar correo** (GAP-125) | Código por correo desde "Tu cuenta". `/me` informa `email_verified` | Mismas pruebas |
| **Términos y privacidad** | Aceptarlos es obligatorio para registrarse (también con Google). Se guarda la versión y la fecha. Las cuentas anteriores ven una pantalla que pide aceptarlos antes de seguir. Páginas en `/legal/terminos` y `/legal/privacidad` | Mismas pruebas |
| **Libro de Reclamaciones** | Formulario público en `/libro-de-reclamaciones` (con o sin cuenta) y `POST /complaints`. Cada hoja se guarda tal cual con número correlativo (`2026-000001`) y se envía copia al consumidor y a `COMPLAINTS_INBOX`, con el plazo de 15 días hábiles y la leyenda sobre INDECOPI | Mismas pruebas |

Correo: Resend, detrás de un puerto (`backend/src/shared/email.rs`). Sin `RESEND_API_KEY` y `EMAIL_FROM`,
en desarrollo los correos (con sus códigos) se escriben en el log, y en producción el servidor no arranca.

Suites: backend 235 → **257** pruebas, Flutter 45 → **48**. `flutter analyze` sin avisos y clippy sin
avisos nuevos.

Pendiente fuera del código:

- **Textos legales.** Términos, privacidad, eliminación de cuenta y Libro de Reclamaciones están como
  **borradores** con [RAZÓN SOCIAL], [RUC], [DIRECCIÓN], [CORREO] y [N.° DE REGISTRO] por completar, y deben
  pasar por un abogado. La prueba `every_page_says_it_is_a_draft_until_reviewed` se borra junto con los
  borradores. Si cambian los textos, se sube `TERMS_VERSION` y las cuentas vuelven a aceptarlos.
- **Banco de datos ante la ANPD**: inscribirlo y poner el código en la política.
- **Resend**: crear la cuenta, verificar el dominio y cargar `RESEND_API_KEY`, `EMAIL_FROM` y
  `COMPLAINTS_INBOX` como secretos en Fly.io (los exige `fly.toml`).
- **Respuesta a los reclamos**: hoy se reciben y se guardan; la respuesta (`response`, `responded_at`) se
  registra a mano, no hay pantalla.

### 🟡 Semana 6 (aplicada y probada en parte): conciliación de Culqi, reportes y suspensión

| Ítem | Qué se hizo | Verificación |
|---|---|---|
| **MVP-16** | `POST /webhooks/culqi` recibe los eventos de cargos. Culqi no firma sus webhooks, así que el cuerpo es solo una pista: el servidor vuelve a leer el cargo en Culqi con la llave secreta (`GET /v2/charges/{id}`) y acredita la compra solo si el cargo salió bien, está etiquetado con esa compra y coincide en monto y moneda. Un barrido cada 10 minutos busca las compras `pending` de entre 15 minutos y 30 días (`GET /v2/charges?amount=&email=`, comparando la etiqueta `purchase_id`). Ambos caminos acreditan una sola vez (`UPDATE … WHERE status = 'pending'`) y dejan constancia en `reconciled_by`. Nada se marca `failed` automáticamente: que Culqi no encuentre el cargo no prueba que no se cobró, así que esos casos los resuelve una persona con `admin purchases`, `purchase-paid` y `purchase-failed`. La URL lleva `?token=CULQI_WEBHOOK_SECRET` | `tests/reports_and_reconciliation.rs` (4 pruebas), más pruebas unitarias del adaptador, del webhook y de la regla de pago |
| **MVP-13, reportes** | "Reportar un problema" en el seguimiento del cliente, en el detalle del trabajo del técnico y en el chat. Solo el cliente o el técnico asignado pueden reportar, siempre a la otra persona, y se admite un reporte abierto por persona y trabajo. Cada reporte se guarda en `reports` y se envía a `REPORTS_INBOX` (o a `COMPLAINTS_INBOX`). Los de seguridad llegan marcados `[URGENTE]`, y la app muestra el 105 | Mismas pruebas (2) y `test/report_problem_test.dart` |
| **MVP-13 y MVP-22, suspensión** | `admin suspend <usuario> --reason`. La cuenta suspendida recibe 403 al iniciar sesión (con contraseña o con Google) y en cada request, con cualquier token, con `code: account_suspended`. La app cierra la sesión y lo explica en el login. Al suspender se cancelan las solicitudes pendientes de la persona, las directas que la nombran y sus ofertas abiertas. El técnico pierde la verificación, así que sale del directorio y no se le puede contratar, y no la recupera al levantar la suspensión. Los trabajos en curso no se tocan: el comando los lista para que una persona decida | Mismas pruebas (2) y `test/session_expiry_test.dart` |

Además, los rechazos del middleware de autenticación ahora salen como `{"error": …}`, igual que el resto del
API. Antes eran texto plano y la app mostraba un error genérico.

Suites: backend 257 → **271** pruebas, Flutter 48 → **52**. `flutter analyze` sin avisos y clippy sin
avisos nuevos.

Pendiente:

- **MVP-07 (comprobantes SUNAT).** No se hizo. Falta decidir entre emitirlos con un OSE o PSE (Nubefact) o
  a mano desde el portal de SUNAT con un reporte diario. En los dos casos hace falta pedir DNI o RUC al
  comprar.
- **Webhook en el panel de Culqi**: registrar `https://<app>.fly.dev/webhooks/culqi?token=…` y cargar
  `CULQI_WEBHOOK_SECRET` en Fly.io. `fly.toml` ya lo exige, así que el despliegue automático se detiene sin él.
- **Reembolsos y contracargos** de Culqi: siguen sin flujo.
- **Respuesta al reportante**: hoy se le escribe a mano. `admin resolve` y `admin dismiss` solo registran la
  decisión.

### 🔜 Pendiente de la semana 1

- **MVP-08 (despliegue).** El código ya está listo para Fly.io (`backend/fly.toml` y
  `.github/workflows/deploy-backend.yml`, y `render.yaml` se eliminó). Falta crear las cuentas, cargar
  los secretos y hacer el primer despliegue: ver `DEPLOYMENT_PENDING.md`.
- **`activeJobController.payFee` y `POST /jobs/{id}/pay`** ya no los llama ninguna pantalla. Se retiran
  con MVP-19.

---

## 0. Resumen

El núcleo transaccional ya es sólido: máquina de estados con concurrencia optimista, créditos con
libro mayor append-only e idempotencia, verificación con revisión humana, cancelación con reembolso
de crédito, Culqi integrado, rate limiting y validación de entrada.

Lo que falta para un MVP está en otro lugar: **en todo lo que rodea al trabajo**. Hoy un técnico no
se entera de que tiene un trabajo, la app no sabe dónde está nadie y ningún trabajo tiene categoría.
Hay un modo de servicio (proyectos) que no lleva a ninguna parte, y faltan los requisitos legales y
de tienda para publicar.

| # | Lo más grave | Por qué bloquea |
|---|---|---|
| 1 | **No hay notificaciones push** | El técnico no se entera de una solicitud directa ni de que ganó una licitación. El cliente no se entera de que llegaron ofertas. Un marketplace sin avisos no funciona |
| 2 | **"Cerca" no sabe qué está cerca** | No hay coordenadas de técnicos ni de trabajos. La distancia es un texto fijo y el mapa usa posiciones inventadas |
| 3 | **El feed de licitaciones no tiene categoría ni zona** | Cada técnico ve todas las licitaciones del país, de todos los oficios, y gasta créditos en ellas |
| 4 | **El modo "Proyecto" es un callejón sin salida** | Los equipos son datos semilla sin dueño. Un trabajo de proyecto nace activo y nadie puede atenderlo, chatear ni cerrarlo |
| 5 | **Un técnico sin verificar puede aceptar trabajos directos** | La verificación solo bloquea la puja. Los 3 créditos de bienvenida bastan para aceptar sin revisión |
| 6 | **No se puede borrar la cuenta ni recuperar la contraseña, y no hay términos ni política de privacidad** | Google Play y App Store rechazan la app. La Ley 29733 aplica (DNI, antecedentes, GPS) |
| 7 | **No hay comprobantes SUNAT por la venta de créditos** | Es una venta de servicios en Perú, así que cada compra necesita boleta o factura |
| 8 | **El backend no está desplegado** | `DEPLOYMENT_PENDING.md`. Sin URL pública no hay APK utilizable |

---

## 1. P0: bloqueantes de lanzamiento

Sin estos puntos no se debe publicar, ni siquiera en una beta cerrada con usuarios reales.

### MVP-01 · No hay notificaciones push 🔴

**Evidencia.** No hay `firebase_messaging` en `pubspec.yaml` ni tabla de tokens de dispositivo, y no se
envía nada desde el backend. Los comentarios lo admiten: `offers_controller.dart:10` y
`chat_controller.dart:15` dicen "the backend has no push/websocket support". Todo funciona por polling
**mientras la pantalla está abierta** (`core/network/polling.dart`).

**Consecuencia.**
- **Solicitud directa:** queda `pending` hasta que el técnico abra la app por casualidad
  (`job_request.rs:109-116`). Nadie le avisa.
- **Licitación:** el técnico no sabe que ganó. Ya se le cobró el crédito (`choose_offer.rs:62-63`) y el
  cliente cree que el técnico está en camino.
- **Ofertas:** el cliente no sabe que llegaron y tiene que mantener abierta la pantalla de licitación.
- **Chat:** los mensajes solo se ven con el chat abierto.

**Mínimo para el MVP.** FCM, con una tabla `device_tokens (user_id, token, platform, updated_at)` y
`POST/DELETE /me/devices`. El backend envía un aviso en estos 6 eventos: solicitud directa recibida,
solicitud aceptada o rechazada, oferta recibida, oferta elegida, mensaje nuevo y trabajo cancelado.
Conviene enviarlos en segundo plano para no bloquear el request. Si se quiere un plan B barato,
alcanza con un enlace `wa.me` al teléfono del otro participante cuando el trabajo esté activo, pero eso
exige pedir y validar el teléfono (hoy no se pide).

### MVP-02 · La app no tiene geolocalización real 🔴

**Evidencia.**
- `technician_profiles` no tiene latitud ni longitud. `distance` es un `TEXT` y el perfil nuevo se crea
  con `"0.5 km"` y pines falsos `0.45/0.35` (`technician/application/save_profile.rs:55-60`).
- El mapa del Home usa coordenadas fijas para los ids 1-4 y 1-3. Todo técnico real cae en
  `_limaCenter` (`home_screen.dart:635-650, 718`).
- `coverage_km` se valida (GAP-32) pero **ninguna consulta lo usa**.
- `job_requests` solo guarda `address` como texto libre, sin coordenadas.
- `/providers` filtra por categoría y ordena por `is_verified, rating`, sin distancia
  (`postgres_technician_repository.rs:195-205`).

**Consecuencia.** La propuesta de valor ("técnicos cerca de ti") no existe. Un cliente de Surco ve a un
técnico de Comas como si estuviera a "0.5 km".

**Mínimo para el MVP.**
1. Guardar `base_lat/base_lng` del técnico al editar su perfil (GPS del dispositivo o un pin en el mapa).
2. Guardar `lat/lng` en `client_addresses` y en `job_requests`, copiadas de la dirección elegida.
3. En `/providers` y en el feed, calcular la distancia con haversine en SQL (con pocos técnicos no
   hace falta PostGIS), filtrar por `distancia <= coverage_km` y devolver la distancia **calculada**.
4. Eliminar `distance`, `pin_top` y `pin_left` del modelo.

Una alternativa más barata es trabajar por **distritos de Lima**: un `district` en el perfil y en la
dirección, con un filtro por igualdad o por una lista de distritos que cubre el técnico. Es menos
preciso, pero se hace en un día y alcanza para validar la demanda.

### MVP-03 · El feed de licitaciones no tiene categoría ni zona 🔴

**Evidencia.** `find_open_bidding_jobs` (`postgres_job_repository.rs:449-457`) devuelve toda licitación
abierta de los últimos 14 días, a cualquier técnico, sin filtrar por oficio ni por distancia. La app
manda la categoría solo dentro del `title` (`mode_chooser_screen.dart:63-90`), y `job_requests` no tiene
columna `category`. Era la "segunda mitad" pendiente de GAP-05.

**Consecuencia.** Un gasfitero ve pedidos de electricidad del otro lado de Lima y puede pujar por ellos.
Cada oferta reserva un crédito (`wallet.rs`), así que las ofertas irrelevantes bloquean créditos durante
14 días. Además, cuando haya volumen el feed será inutilizable.

**Mínimo para el MVP.** Una columna `category` en `job_requests` validada contra el catálogo canónico
(el mismo de GAP-32), que la app envíe como campo propio. El feed filtra por
`category = ANY(tp.categories)` y por zona (MVP-02). `submit_offer` debe aplicar la misma regla en
el servidor, no solo el feed.

### MVP-04 · El modo "Proyecto" no tiene a nadie del otro lado 🔴

**Evidencia.**
- `tech_teams` no tiene `user_id` ni dueño (`0002_cerca_features.sql:30-46`). Son 3 equipos de semilla
  con precios fijos (`0007`).
- Un trabajo `project` es gratis, así que **nace `Active`** (`job_request.rs:116`), sin técnico asignado.
- `advance_progress` exige `AssignedTechnician` (`advance_progress.rs:41`): nadie puede avanzarlo.
- `is_job_participant` no tiene caso para equipos (`job_participation.rs:23-30`): nadie del equipo
  puede chatear.
- El trabajo queda activo para siempre y ocupa un cupo de los 10 que tiene el cliente
  (`create_job.rs:7`).

**Consecuencia.** El cliente "solicita una visita" a un equipo que no existe y no recibe nada. Peor
aún, la app muestra calificaciones y proyectos inventados como si fueran reales.

**Recomendación para el MVP: ocultar el modo Proyecto.** Que no se pueda crear un `project` en el
backend (`create_job.rs:31`) ni en la app, y retirar los equipos semilla del Home. Se puede volver a
activar cuando exista un modelo de "equipo" con un técnico responsable. Si se quiere medir la demanda,
la alternativa es un formulario "cuéntanos tu proyecto" que llegue a un correo o WhatsApp interno.

### MVP-05 · La verificación solo bloquea la puja, no la contratación directa 🔴

**Evidencia.**
- `submit_offer.rs:54` exige `is_verified`, pero `respond_direct_job.rs:37-46` (aceptar) **no lo exige**.
- `/providers` devuelve técnicos sin verificar (`ORDER BY tp.is_verified DESC`, sin `WHERE`), así que el
  cliente puede contratarlos directamente.
- Los 3 créditos de bienvenida se otorgan al primer `wallet()` sin importar la verificación
  (`postgres_credit_repository.rs:25`).

**Consecuencia.** Cualquiera se registra como técnico, sin documentos, aparece en el listado, recibe un
trabajo directo y lo acepta con un crédito gratis. Así entra a la casa del cliente sin pasar la
revisión de antecedentes, que es justo lo que la insignia promete.

**Solución.**
1. Exigir `is_verified` en `accept`, con el mismo error `TechnicianNotVerified`.
2. Que `/providers` devuelva solo técnicos verificados, o al menos que no se pueda crear un trabajo
   `direct` hacia uno sin verificar (`create_job.rs`).
3. Otorgar los créditos de bienvenida **al aprobar la verificación** (`verify_technician.rs`), no al
   leer la billetera. Así cerrar varias cuentas para cosechar créditos gratis deja de valer la pena.

### MVP-06 · Faltan requisitos de tienda y legales 🔴

| Falta | Evidencia | Por qué bloquea |
|---|---|---|
| **Eliminar cuenta** | No hay endpoint ni pantalla. `grep "eliminar cuenta"` no encuentra nada | Google Play (desde 2024) y App Store exigen borrar la cuenta desde la app **y** desde una URL web |
| **Recuperar contraseña** | No existe. `bin/seed.rs:21` lo menciona como "once it exists" | Un usuario que olvida la clave pierde la cuenta. Soporte no tiene cómo ayudarle |
| **Verificar correo** | No existe (GAP-125) | Sin esto, recuperar la contraseña por correo es inseguro y el pre-hijack se cierra a medias |
| **Términos y política de privacidad** | No existen en `lib/` | Play exige la URL de la política. La **Ley 29733** obliga a pedir consentimiento para tratar DNI, antecedentes penales (dato sensible) y ubicación GPS, y a declarar el banco de datos ante la ANPD |
| **Consentimiento de ubicación del técnico** | Se publica GPS en `POST /jobs/{id}/location` sin aviso ni retención definida (GAP-45) | La Data Safety de Play pide declarar el uso y la retención |
| **Libro de Reclamaciones** | No existe | El Código de Protección al Consumidor exige un Libro de Reclamaciones virtual a quien vende en línea, y aquí se venden créditos |

**Mínimo.** `DELETE /me` que anonimice al usuario: el historial de trabajos y el libro mayor se
conservan por motivos contables, pero se borran el nombre, el correo, el teléfono, los documentos del
bucket y las ubicaciones. Recuperar la contraseña por código de 6 dígitos enviado por correo (con
Resend, SES o similar). Términos y política alojados en una página estática y aceptados con un
checkbox en el registro, guardando `terms_accepted_at` y la versión. Un formulario simple de Libro
de Reclamaciones que llegue a un correo.

### MVP-07 · La venta de créditos no emite comprobante 🔴

**Evidencia.** `purchase_credits.rs` cobra con Culqi y suma créditos al libro mayor. No hay boleta,
factura ni datos fiscales (DNI o RUC) del técnico.

**Consecuencia.** Cada paquete (S/ 20, S/ 45, S/ 100) es una venta gravada con IGV y necesita un
comprobante electrónico. Muchos técnicos con RUC además van a pedir factura para deducir el gasto.

**Mínimo.** Pedir DNI o RUC al comprar, y emitir la boleta o factura con un OSE o PSE (Nubefact, por
ejemplo, tiene API) después de `complete_purchase`. Guardar el número de comprobante en
`credit_purchases`. Al inicio, si el volumen es bajo, se puede emitir a mano desde el portal de SUNAT
con un reporte diario de compras pagadas. Conviene también revisar que los precios del paquete ya
incluyan IGV: `pack.rs:16` los marca como **PLACEHOLDER PRICING**.

### MVP-08 · El backend no está desplegado 🔴

`DEPLOYMENT_PENDING.md` lo dice: Render fue eliminado, la cuota de Railway se agotó y no hay URL. A la
vez, `render.yaml` sigue configurado con `plan: free` en `oregon`. En el plan free de Render el servicio
se duerme a los 15 minutos, y la primera petición tarda unos 50 segundos. Con polling y login eso se
siente como una app rota.

**Mínimo.** Un contenedor siempre encendido. Las opciones de bajo costo son Fly.io o Koyeb (con región
en São Paulo, más cerca de Lima), Cloud Run con `min-instances=1`, o un VPS pequeño. Supabase en
`sa-east-1`. Dos detalles a tener en cuenta:
- El rate limiter es **en memoria** (`shared/rate_limit.rs:20`, "resets on restart"). Con una sola
  instancia sirve, pero no hay que escalar a más de una sin moverlo a Postgres o Redis.
- Hay que configurar `PAYMENTS_MODE=culqi` con llaves de prueba en staging, y de producción solo
  cuando Culqi apruebe el comercio. La aprobación tarda días, así que conviene pedirla ya.

---

## 2. P1: huecos del ciclo de vida del trabajo

No impiden lanzar, pero generan los primeros tickets de soporte y los primeros abusos.

### MVP-09 · El técnico no puede salir de un trabajo aceptado 🟠

`cancel_job.rs:21-25` lo decide así a propósito: solo el cliente cancela. Pero no existe la alternativa,
de modo que el técnico que no puede ir no tiene cómo avisarlo en la app. El cliente se queda esperando
y el trabajo sigue `active`.

**Peor aún:** si el técnico simplemente no aparece y el cliente cancela en el paso 0, **el técnico
recupera su crédito** (`job_request.rs:216-221`). Así, no presentarse no le cuesta nada.

**Solución.** Un `POST /jobs/{id}/withdraw` para el técnico asignado, con motivo obligatorio. El
trabajo puede volver a `pending` si era una licitación, para que el cliente elija otra oferta, o
cancelarse si era directo. El crédito **no** se reembolsa. Además, una columna `cancelled_by_role`
(o derivarla de `cancelled_by`) permite contar abandonos por técnico (ver MVP-14).

### MVP-10 · El técnico se marca "Finalizado" solo 🟠

`advance_timeline` llega a `Completed` cuando el técnico avanza 3 veces (`job_request.rs:231-242`). El
cliente no confirma nada (es la decisión de producto pendiente n.º 2 del plan anterior).

**Consecuencia.** El cliente puede encontrar el trabajo "terminado" sin que nadie haya ido. Como el
cliente ya no paga a Cerca, el daño es reputacional, no económico. Aun así, queda un `completed` que no
significa nada.

**Solución mínima.** Que "Finalizado" lo marque el técnico y que el cliente tenga 48 h para tocar
"Hubo un problema", lo que abre un reporte (MVP-13). Si no lo hace, se confirma solo. No hace falta un
nuevo estado: basta con `completed_at` y una bandera `disputed`.

### MVP-11 · No hay expiración más allá de la licitación 🟠

| Estado | ¿Expira? | Efecto |
|---|---|---|
| Licitación `pending` | A los 14 días, **de forma perezosa** (`pack.rs:33`): sale del feed, pero en la BD sigue `pending` | El cliente la ve "abierta" para siempre en su historial. La app no muestra que venció (no hay "expir" en `lib/`) |
| Directo `pending` sin respuesta | **Nunca** | Ocupa un cupo de los 10 del cliente y no le dice que busque a otro |
| `active` sin avance | **Nunca** | El trabajo queda activo indefinidamente y el cliente no puede calificar |

**Solución.** Un job programado (un `tokio::spawn` con intervalo basta para una instancia) que pase a
`cancelled` con `cancellation_reason = 'expired'` las licitaciones a los 14 días, los directos sin
respuesta a las 24-48 h y los activos sin avance a los 7 días (estos con aviso previo). Cada caso
debería notificarse (MVP-01) y, en los directos, sugerir "publicar como licitación".

### MVP-12 · El trabajo directo no tiene precio 🟠

Solo la licitación fija `agreed_price` (`assign_winner`). En un directo queda `None` y la app muestra
"Directo con el técnico" en el seguimiento, la calificación y el historial (`agreed_price_label.dart`):
el cliente no ve ningún monto. No hay endpoint para proponerlo ni para aceptarlo.

**Solución mínima.** Que el técnico indique un precio estimado al aceptar (`POST /jobs/{id}/accept` con
`{price, eta}`), igual que en una oferta. Así ambos modos tienen el mismo contrato y el cliente sabe
qué va a pagar antes de que el técnico salga.

### MVP-13 · No hay forma de reportar ni de bloquear 🟠

No existe "reportar usuario", "reportar reseña", "bloquear" ni soporte dentro de la app (`grep` sin
resultados). En un servicio en el que un desconocido entra a tu casa, es lo primero que se va a
necesitar.

**Mínimo.** Una tabla `reports (reporter_id, job_id, target_user_id, reason, detail, status)` y un botón
"Reportar un problema" en el detalle del trabajo y en el chat, que avise a un correo interno. También
hace falta la operación del lado administrador: `is_suspended` en `users`, que haga fallar el login, la
puja y la aceptación con 403. Puede vivir en el mismo binario CLI que `verify_technician`.

### MVP-14 · La reputación no refleja lo que importa 🟠

- Un técnico nuevo aparece con **5.0 ★ y 0 reseñas** (`save_profile.rs:54` y
  `COALESCE(avg, 5.0)` en `postgres_technician_repository.rs:337`). Se ve mejor que uno con 4.8 y 40
  reseñas. Debería mostrarse "Nuevo" mientras tenga menos de 3 reseñas, sin número.
- Las cancelaciones y los abandonos del técnico no cuentan para nada (MVP-09).
- La calificación no tiene consecuencias (decisión n.º 7): no hay umbral de suspensión ni orden por
  calidad más allá de `rating DESC`.
- El técnico no puede responder una reseña, y nadie puede moderarla.

### MVP-15 · La verificación no se invalida cuando cambia el oficio 🟠

Volver a subir un documento obligatorio **sí** retira la verificación
(`postgres_technician_repository.rs:271-277`, probado en `document_upload.rs:429`). Lo que sigue abierto:

- Un técnico verificado como electricista puede cambiar su `oficio` y sus `categories` a gas o a
  cualquier otra cosa sin nueva revisión (`save_profile.rs:40-46`).
- El revisor no tiene cómo **ver** los documentos: `verify_technician --list` muestra nombre y correo,
  pero no hay `presign_get` (GAP-37). Hoy depende de entrar al panel de Supabase Storage.
- No existe el estado "rechazado" ni un motivo que se le muestre al técnico (GAP-31, a medias), así que
  un técnico rechazado no sabe qué corregir.

**Solución.** Cambiar de oficio o de categorías pone `is_verified = false` y deja el perfil "en
revisión", igual que ya ocurre al volver a subir un documento. Además, `verify_technician --show <id>` imprime URLs firmadas de 10
minutos, y un `--reject <id> --reason` guarda el motivo que la app muestra en Documentos.

### MVP-16 · Las compras de créditos pueden quedar `pending` para siempre 🟠

`purchase_credits.rs:108-118` deja en `pending` la compra cuya respuesta de Culqi fue incierta
(timeout o error interno), "for reconciliation". **No hay reconciliación**: no se recibe el webhook de
Culqi (no hay ruta) y no hay ningún proceso que consulte el cargo. Si Culqi sí cobró, el técnico pagó y
no recibe créditos, y además un reintento con el mismo id le responde `PaymentPending` para siempre.

**Solución.** Un webhook `POST /webhooks/culqi` con verificación de firma, que llame a
`complete_purchase` o a `fail_purchase`, más un barrido periódico de las compras `pending` de más de 15
minutos que consulte `GET /charges?reference=` en Culqi. A falta de eso, al menos un comando CLI para
resolverlas a mano.

Faltan también los **reembolsos y contracargos**: no existe ningún flujo, aunque el libro mayor ya
admite el motivo `adjustment`.

### MVP-17 · El cliente no puede preguntar antes de elegir 🟡

En una licitación abierta no hay técnico asignado, así que `is_job_participant` impide chatear. Ni el
cliente ni los postores pueden aclarar el trabajo antes de que haya oferta elegida (es la decisión
pendiente n.º 11). Los técnicos ofertan a ciegas con el título y nada más.

**Mínimo.** Permitir que el cliente adjunte 1-3 fotos y una descripción más larga al crear el trabajo.
Hoy solo hay un `title`, y una foto del problema reduce mucho las ofertas a ciegas.

---

## 3. P2: limpieza de deuda heredada del modelo anterior

Restos del modelo en el que el cliente pagaba. Confunden y agrandan la superficie de ataque.

| # | Qué | Evidencia | Acción |
|---|---|---|---|
| MVP-18 | Los **métodos de pago del cliente** siguen existiendo, pero el cliente ya no paga nada | `client/interfaces/http/routes.rs:14`, con `detail` de hasta 120 caracteres en texto libre (GAP-126: ahí cabe un número de tarjeta) | Quitar el endpoint, la pantalla y la tabla |
| MVP-19 | `POST /jobs/{id}/pay`, `fee_*`, `payment_done` y `job_payments` ya no sirven | `pay_fee.rs`, `fee_amount_for` siempre `0` (`job_request.rs:47`) | Desactivar la ruta. Dejar las columnas y borrarlas en una migración posterior |
| MVP-20 | `CercaSeedData` todavía alimenta la UI | `cerca_controller.dart:103-140`: `selectedProvider` recurre a técnicos falsos y `sortedOffers` lista **ofertas semilla** | Borrar todo uso de datos semilla en la UI. Sin datos del servidor, mostrar un estado vacío |
| MVP-21 | Hay precios de equipos y costos de "mano de obra / materiales" fijos en la BD | `0007_peru_currency_seed_data.sql:13-15` | Retirarlos junto con el modo Proyecto (MVP-04) |
| MVP-22 | El JWT dura 7 días, sin refresh y sin revocación | `jwt_token_service.rs:35` (GAP-25) | Sin revocación, suspender a alguien (MVP-13) no lo saca de la app. Como mínimo, comprobar `is_suspended` en el middleware |

---

## 4. Decisiones de producto que hay que tomar ya

Cada una cambia el diseño. Las marcadas ✅ ya se tomaron en el código desde septiembre.

| # | Pregunta | Estado | Mi recomendación para el MVP |
|---|---|---|---|
| 1 | ¿Quién paga a Cerca? | ✅ El técnico, con créditos | Mantener |
| 2 | ¿El cliente confirma el fin del trabajo? | ❌ Abierta | Confirmación implícita a las 48 h con opción "hubo un problema" (MVP-10) |
| 3 | ¿"Verificado" lo da un humano? | ✅ Sí, por CLI | Mantener, y extenderlo a los directos (MVP-05) |
| 4 | ¿Cuánto vale un crédito y cuántos se regalan? | ⚠️ Placeholder (`pack.rs:16`) | Validar con 10 técnicos reales antes de fijar precios. 3 de bienvenida, otorgados al verificar |
| 5 | ¿Se cobra un crédito por **ganar** o por **ofertar**? | ✅ Por ganar | Mantener: el técnico solo paga cuando hay trabajo |
| 6 | ¿El técnico puede retirarse? ¿Con qué costo? | ✅ Sí, sin reembolso (semana 4) | Sí, sin reembolso del crédito y con conteo de abandonos (MVP-09) |
| 7 | ¿Se lanza el modo Proyecto? | ❌ Abierta | **No**. Ocultarlo (MVP-04) |
| 8 | ¿Zona por GPS o por distrito? | ✅ Distrito (semana 2) | Distritos de Lima para el MVP y GPS después (MVP-02) |
| 9 | ¿En qué ciudad o distritos se lanza? | ❌ Abierta | Empezar con 5-8 distritos contiguos para asegurar oferta suficiente |
| 10 | ¿El pago del trabajo (cliente → técnico) pasa por Cerca? | ✅ No, es directo (efectivo o Yape) | Mantener, y dejarlo claro en los términos: Cerca no responde por ese pago |
| 11 | ¿Se pide teléfono? | ❌ No se pide | Sí, al menos al técnico (soporte, WhatsApp, Yape) |

---

## 5. Lo que **no** hace falta para el MVP

Para no inflar el alcance:

- **WebSockets o chat en tiempo real.** Polling más push alcanza.
- **PostGIS.** Haversine en SQL o distritos.
- **Pagos cliente → técnico dentro de la app.** Agrega PCI, retenciones, comprobantes del técnico y
  disputas por dinero. Mejor después de validar.
- **Panel de administración web.** Un CLI (`verify_technician`, ampliado con reportes, suspensiones y
  compras pendientes) sirve hasta tener cientos de técnicos.
- **Refresh tokens.** Basta con comprobar la suspensión en el middleware (MVP-22).
- **Paginación** (GAP-35). Los `LIMIT 100/200` actuales alcanzan para el volumen inicial.
- **iOS.** Si los técnicos objetivo usan sobre todo Android, lanzar primero en Android ahorra la cuenta
  de Apple, TestFlight y la revisión.

---

## 6. Plan sugerido (orden de ejecución)

Calculado para una persona. Cada bloque deja algo que se puede probar.

| Semana | Entregable | Ítems |
|---|---|---|
| **1** | Backend desplegado y modo Proyecto oculto. Verificación exigida en directos. Créditos de bienvenida al verificar | MVP-08, 04, 05, 20, 21 |
| **2** | Categoría y zona (distrito) en trabajos, perfiles y feed | MVP-02, 03 |
| **3** | Push con FCM en los 6 eventos. Teléfono del técnico | MVP-01 |
| **4** | Expiraciones, retiro del técnico, precio en el directo, insignia "Nuevo" | MVP-09, 11, 12, 14 |
| **5** | Borrar cuenta, recuperar contraseña, términos, privacidad, Libro de Reclamaciones | MVP-06 |
| **6** | Comprobantes (manual o Nubefact), webhook de Culqi, reportes y suspensión. ✅ 13 y 16; 07 pendiente | MVP-07, 13, 16 |
| **→** | **Beta cerrada**: 10-20 técnicos verificados a mano y clientes invitados en 5-8 distritos | |
| después | Invalidar la verificación al cambiar datos, confirmación del cliente, fotos en la solicitud, limpieza del modelo anterior | MVP-10, 15, 17, 18, 19, 22 |

**Pruebas que deberían acompañar cada cambio** (con el patrón `#[sqlx::test]` que ya existe):

1. `an_unverified_technician_cannot_accept_a_direct_job` (MVP-05)
2. `welcome_credits_are_granted_on_verification_not_on_first_read` (MVP-05)
3. `a_project_job_cannot_be_created` (MVP-04)
4. `the_bid_feed_only_shows_jobs_in_the_technicians_categories_and_zone` (MVP-03)
5. `submit_offer_rejects_a_job_outside_the_technicians_categories` (MVP-03)
6. `an_unanswered_direct_job_expires_and_frees_the_clients_slot` (MVP-11)
7. `a_technician_who_withdraws_keeps_no_refund` (MVP-09)
8. `cancelling_after_a_no_show_does_not_refund_the_technician` (MVP-09, una vez decidida la regla)
9. `changing_trade_clears_verification` (MVP-15)
10. `a_deleted_account_cannot_log_in_and_its_documents_are_gone` (MVP-06)
11. `a_suspended_user_is_refused_with_a_valid_token` (MVP-13, MVP-22)
12. `a_pending_purchase_is_completed_by_the_culqi_webhook_once` (MVP-16)
