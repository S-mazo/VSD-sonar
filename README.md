# VSD - Sonar (`Sonar Volume & Switcher`)

Plugin nativo en **Rust** para **VSD Craft / StreamDock** (probado en M18) que muestra **en tiempo real** el volumen real de cada canal de **SteelSeries Sonar** y, al pulsar un botón, **cambia la salida de audio predeterminada de Windows** a ese canal.

---

## ¿Por qué existe este plugin?

Los plugins habituales para controlar SteelSeries Sonar desde un StreamDock permiten mutear o cambiar salidas, pero **no muestran el volumen real** de cada canal en la tecla.

La idea aquí es simple y súper práctica:
1. Ves de un vistazo el volumen exacto (barra y/o porcentaje) de **Gaming**, **VoiceChat**, **Media** o **Aux** directamente en tu VSD M18.
2. **Pulsas** el botón del canal que quieres ajustar → Windows cambia su salida de audio predeterminada a ese canal virtual de Sonar.
3. Usas la **ruedita física de volumen de tu teclado** para subir o bajar ese canal al instante, sin abrir la interfaz de SteelSeries GG.

El botón correspondiente al canal activo se resalta automáticamente con un borde personalizable para que siempre sepas qué canal controla tu ruedita.

---

## Características

- **Volumen en tiempo real y bajo consumo**: realiza un único polling HTTP local compartido hacia `127.0.0.1` y **solo redibuja** (`setImage`) las teclas cuando cambia el volumen, el estado de mute, la salida predeterminada o la configuración.
- **Cambio de salida predeterminada de Windows**: al pulsar la tecla, establece el canal de Sonar (`Gaming`, `Chat`, `Media` o `Aux`) como dispositivo de reproducción predeterminado en los tres roles de Windows (`eConsole`, `eMultimedia`, `eCommunications`) mediante `IPolicyConfig`.
- **Borde indicador de canal activo**: resalta visualmente qué botón coincide con la salida predeterminada actual de Windows.
- **Altamente personalizable desde el Property Inspector**:
  - Selección de canal: `Gaming`, `Chat (VoiceChat)`, `Media`, `Aux`, `Master` (solo lectura), `Mic` (solo lectura).
  - **Tus propios íconos**: carga cualquier imagen PNG, JPG o SVG (se redimensiona automáticamente a 144×144 px).
  - **Barra de volumen**: activar/desactivar, posición (abajo, arriba, izquierda, derecha), grosor, color activo y color de fondo.
  - **Porcentaje**: activar/desactivar, posición (centro, arriba, abajo), tamaño de fuente y color.
  - **Etiqueta opcional** e **indicador visual de `MUTE`** con color personalizable.
  - **Intervalo de actualización** configurable (150–5000 ms, por defecto 500 ms).
- **Binario nativo único en Rust**: sin depender de Node.js ni Python en tiempo de ejecución.

---

## Requisitos

- **Windows 10 / 11**
- **SteelSeries GG** con **Sonar** habilitado (actualmente en **modo Clásico**)
- **VSD Craft / StreamDock**
- **Rust** (`cargo` / `rustc`) para compilar desde el código fuente

---

## Instalación rápida

1. Clona este repositorio:
   ```powershell
   git clone https://github.com/S-mazo/VSD-sonar.git
   cd VSD-sonar
   ```
2. Ejecuta el script de compilación e instalación:
   ```powershell
   .\build-and-install.ps1
   ```
   Esto compila `sonar-volume-plugin.exe` en modo `--release`, lo copia dentro de `com.smazo.sonar-volume.sdPlugin\bin\` e instala el paquete completo en:
   ```
   %AppData%\HotSpot\StreamDock\plugins\com.smazo.sonar-volume.sdPlugin
   ```
3. Reinicia **VSD Craft / StreamDock**.
4. En la categoría **SteelSeries Sonar**, arrastra la acción **Volumen Canal Sonar** a tus botones y configúralos a tu gusto.

---

## Arquitectura técnica

El plugin está organizado en módulos pequeños y claros dentro de `src/`:

| Archivo | Responsabilidad |
| --- | --- |
| `src/main.rs` | Punto de entrada, lectura de argumentos CLI de StreamDock (`-port`, `-pluginUUID`, `-registerEvent`), modo de diagnóstico `--test-sonar` y log en `%TEMP%\sonar-volume-plugin.log`. |
| `src/sonar.rs` | Descubre dinámicamente el puerto de Sonar leyendo `coreProps.json` → `https://{ggEncryptedAddress}/subApps` y consulta `GET /volumeSettings/classic`. Si SteelSeries GG se reinicia y cambia de puerto, se redescubre automáticamente. |
| `src/audio.rs` | Integración con Windows Core Audio (`IMMDeviceEnumerator` para leer la salida predeterminada y `IPolicyConfig::SetDefaultEndpoint` para cambiarla). |
| `src/render.rs` | Generador de imágenes **SVG de 144×144** codificadas en Base64 (`data:image/svg+xml;base64,...`) combinando ícono propio, barra, porcentaje, etiqueta, estado mute y borde activo. |
| `src/streamdock.rs` | Cliente WebSocket compatible con VSD / StreamDock (`willAppear`, `willDisappear`, `didReceiveSettings`, `keyDown`, `setImage`, `getSettings`). |

Estructura del paquete `.sdPlugin`:

```text
com.smazo.sonar-volume.sdPlugin/
├── manifest.json       # Metadatos y UUIDs en minúsculas (requerido por VSD)
├── en.json / es.json   # Localización en inglés y español
├── imgs/               # Íconos del plugin y de la acción (144×144)
├── ui/channel.html     # Property Inspector personalizable
└── bin/                # Generado al compilar: sonar-volume-plugin.exe
```

> **Nota sobre la API de Sonar**: SteelSeries Sonar no expone WebSockets ni eventos push para volumen; solo ofrece endpoints HTTP REST locales. Por eso el plugin usa una única tarea de polling compartida para todos los botones y evita enviar `setImage` cuando nada ha cambiado.

---

## Depuración

Puedes probar la conexión con Sonar, la lectura de la salida predeterminada de Windows y la generación de SVG sin abrir StreamDock:

```powershell
.\target\release\sonar-volume-plugin.exe --test-sonar
Get-Content "$env:TEMP\sonar-volume-plugin.log"
```

También puedes revisar `%TEMP%\sonar-volume-plugin.log` cuando el plugin esté corriendo dentro de VSD Craft para verificar conexiones WebSocket, errores de polling o cambios de dispositivo de salida.

---

## Licencia

Proyecto personal de código abierto. Siéntete libre de usarlo, modificarlo y adaptarlo a tu setup.
