# Despliegue pendiente

Estado: **el código está listo para Fly.io**. Falta crear las cuentas, cargar los secretos y hacer el
primer despliegue. Las instrucciones técnicas completas están en
[`backend/README.md`](backend/README.md#deploying).

## Arquitectura

```text
Flutter (Android)
        |
        v
Backend Rust en Fly.io (región gru, São Paulo), 1 máquina siempre encendida
        |-- Supabase Postgres  (sa-east-1, São Paulo)
        `-- Supabase Storage   (bucket privado para documentos)
```

Supabase aloja la base de datos y los documentos privados. El backend Rust controla la autenticación,
los roles, las solicitudes, las ofertas, las licitaciones y las autorizaciones. La app móvil nunca se
conecta a PostgreSQL ni contiene credenciales de Supabase.

Render quedó descartado: el plan gratis apaga el servicio a los 15 minutos y la primera petición tarda
unos 50 segundos, lo que hace que la app parezca rota. `render.yaml` se eliminó y se reemplazó por
`backend/fly.toml`.

## Pasos (en orden)

1. **Culqi.** Pedir ya la aprobación del comercio, porque tarda días. Mientras tanto, usar un entorno de
   staging con pagos simulados (ver `backend/README.md`).
2. **Supabase.** Crear el proyecto en `sa-east-1` y copiar la cadena **Session pooler** (puerto `5432`,
   nunca el `6543`). Crear un bucket **privado** y una llave S3.
3. **Cambiar** cualquier contraseña de base de datos que se haya compartido antes en mensajes,
   capturas o registros.
4. **Firebase (notificaciones push).** Crear un proyecto en la consola de Firebase y agregarle una app
   Android con el paquete `com.salvador.cerca`. Luego:
   - Configuración del proyecto → Cuentas de servicio → **Generar nueva clave privada**. Ese archivo JSON
     completo va como secreto `FCM_SERVICE_ACCOUNT_JSON` en Fly.io (paso 7). Sin él el backend funciona, pero
     no envía notificaciones; el despliegue automático lo exige.
   - Configuración del proyecto → Tus apps → la app Android: copiar `apiKey`, `appId`, `messagingSenderId` y
     `projectId` como variables de repositorio `FIREBASE_API_KEY`, `FIREBASE_APP_ID`,
     `FIREBASE_MESSAGING_SENDER_ID` y `FIREBASE_PROJECT_ID`. Son públicas (viajan dentro del APK), por eso
     son variables y no secretos.
5. **Correo (Resend).** Crear la cuenta en resend.com, verificar el dominio y crear una llave. Van como
   secretos `RESEND_API_KEY`, `EMAIL_FROM` (por ejemplo `Cerca <no-responder@tu-dominio.pe>`) y
   `COMPLAINTS_INBOX` (el buzón del equipo que atiende el Libro de Reclamaciones). En producción el servidor
   no arranca sin los dos primeros. `REPORTS_INBOX` (opcional) recibe los "Reportar un problema"; si no se
   define, llegan a `COMPLAINTS_INBOX`.
6. **Textos legales.** Completar los datos de la empresa en `backend/src/features/legal/pages/*.html`,
   hacerlos revisar por un abogado e inscribir el banco de datos ante la ANPD.
7. **Fly.io.** Instalar `flyctl`, ejecutar `fly auth login` y luego, desde `backend/`:
   `fly apps create <nombre>`, `fly secrets set …`, `fly deploy` y `fly scale count 1`. El comando
   exacto con todos los secretos está en el README.
8. **Comprobar** que `https://<nombre>.fly.dev/health` responda `ok`.
   Luego, en el panel de Culqi → Eventos → Webhook, registrar
   `https://<nombre>.fly.dev/webhooks/culqi?token=<CULQI_WEBHOOK_SECRET>` para los eventos de cargos.
   Sin el webhook, las compras inciertas igual se concilian con el barrido cada 10 minutos, pero más tarde.
9. **GitHub, despliegue automático:**
   - Crear el Environment `production` (Settings → Environments), restringido a la rama `main`, con el
     secreto `FLY_API_TOKEN` (obtenido con `fly tokens create deploy --app <nombre>`).
   - Crear la variable de repositorio `FLY_APP_NAME = <nombre>`.

   Desde entonces, cada push a `main` que toque `backend/**` corre las pruebas, verifica que existan
   los secretos, despliega y prueba `/health`.
10. **GitHub, app:** crear la variable de repositorio `API_BASE_URL = https://<nombre>.fly.dev` y
   ejecutar **Build Android APK**.
11. **Verificar a los primeros técnicos.** El Home solo muestra técnicos verificados, así que estará
   vacío hasta aprobarlos:
   `fly ssh console --app <nombre> -C "/app/verify_technician --list"`.
12. **Probar en un dispositivo real:** registro, inicio de sesión, perfil, dirección, solicitud directa
   (aceptar y rechazar), licitación, compra de créditos, documentos y cierre de sesión.

## Costo aproximado

| Servicio | Plan | Costo mensual estimado |
|---|---|---|
| Fly.io | 1 × `shared-cpu-1x`, 512 MB, siempre encendida | ~US$ 3-4 |
| Supabase | Free para empezar; Pro (US$ 25) al tener usuarios reales, porque el gratis se pausa tras una semana sin actividad | US$ 0 → 25 |

Conviene confirmar los precios en las páginas de cada proveedor antes de contratar.

## Migración de datos

Al apuntar `DATABASE_URL` a una base vacía, el backend crea el esquema automáticamente. Esto no copia
usuarios, solicitudes ni ofertas de una base anterior. Para conservarlos, hay que respaldar con
`pg_dump` y restaurar en Supabase antes del primer arranque.

## Distribución temporal

Mientras no se use Google Play Internal Testing, los APK se descargan desde:

```text
GitHub → Actions → Build Android APK → Artifacts → cerca-android-<número>
```

Para iOS hace falta configurar la firma de Apple y usar TestFlight: un APK de Android no se puede
instalar en un iPhone.
