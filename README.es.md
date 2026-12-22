# VSD - Sonar (`Sonar Volume & Switcher`)

[English](README.md) | **Español**

Plugin nativo en **Rust** para **VSD Craft / StreamDock** (probado en M18) que te da control total y ligero sobre **SteelSeries Sonar**: **volumen en tiempo real** (barra y/o porcentaje), **cambio de salida predeterminada de Windows con un toque**, **soporte para GIFs animados**, **interfaz bilingüe (ES/EN)** y **6 acciones listas para usar**.

---

## ¿Por qué existe este plugin?

Los plugins habituales para SteelSeries Sonar permiten mutear o cambiar salidas, pero **no muestran el volumen real** de cada canal en la tecla.

Con **VSD - Sonar**:
1. Ves en tiempo real el volumen exacto (barra y/o porcentaje) de **Gaming**, **Chat (VoiceChat)**, **Media** o **Aux** en tu M18.
2. **Pulsas** el botón del canal → Windows cambia su salida predeterminada a ese canal virtual de Sonar.
3. Ajustas el volumen con la **ruedita física de tu teclado**, sin abrir la interfaz de SteelSeries GG.

El botón que coincide con la salida predeterminada actual de Windows se resalta con un borde personalizable para que siempre sepas qué canal controla tu ruedita.

---

## Acciones (v0.2.0)

| Acción | Descripción |
| --- | --- |
| **Volumen Canal Sonar** | Muestra el volumen en tiempo real (barra + porcentaje + indicador mute) y cambia la salida predeterminada de Windows al pulsar. |
| **Mutear canal Sonar** | Muestra el estado de silencio y alterna el mute de cualquier canal (`Master`, `Gaming`, `Chat`, `Media`, `Aux`, `Mic`). |
| **Fijar volumen Sonar** | Fija un volumen exacto (`0–100%`) o sube/baja por pasos (`+/- %`) al pulsar. |
| **Cambiar salida de Sonar** | Cambia el dispositivo físico de salida para un canal de Sonar (o todas las salidas), con opción de **alternar** entre dos dispositivos. |
| **Cambiar entrada de Sonar** | Cambia el micrófono de entrada para Sonar `Mic`, con opción de **alternar** entre dos micrófonos. |
| **Cargar preset de Sonar** | Carga cualquier preset/configuración de EQ guardada en SteelSeries Sonar con un toque. |

---

## Características

- **Soporte para GIFs animados**: sube **PNG, JPG, SVG o GIFs animados** como ícono en cualquiera de las 6 acciones. Si usas un GIF sin capas de texto/barra encima, se envía tal cual para que StreamDock lo anime nativamente.
- **Interfaz bilingüe (Español / English)**: detecta automáticamente el idioma de StreamDock o te permite cambiarlo manualmente dentro del Property Inspector.
- **Altamente personalizable**: activa y ajusta barra de volumen (posición, grosor, colores), porcentaje (posición, tamaño, color), etiqueta opcional, color de mute y borde de salida activa.
- **Binario nativo único en Rust**: sin Node.js ni Python en tiempo de ejecución.
- **Polling inteligente compartido**: realiza una única petición HTTP local a `127.0.0.1` **solo cuando hay botones en vivo visibles (`Volumen Canal` o `Mutear`)** y solo envía `setImage` cuando algo realmente cambia.

---

## ¿Por qué se usa polling? (Y por qué casi no consume recursos)

La **API local de SteelSeries Sonar no expone WebSockets ni eventos push**; solo ofrece endpoints HTTP REST locales (`GET /volumeSettings/classic`, `PUT ...`). Como no existe un canal de eventos al que suscribirse, el polling es la única forma fiable de detectar cambios hechos fuera del plugin (por ejemplo, con la ruedita de tu teclado o dentro de SteelSeries GG).

Para que el consumo sea mínimo:
- Todos los botones en vivo comparten **una sola petición HTTP** a `127.0.0.1` por ciclo (por defecto `500 ms`, configurable entre `150–5000 ms`).
- Si solo usas botones estáticos (presets, cambio de dispositivo), **el polling se pausa automáticamente**.
- El plugin guarda el último estado dibujado y **solo envía `setImage`** cuando cambia el volumen, el mute, la salida predeterminada o la configuración.
- Las acciones disparadas desde el plugin (`Mutear`, `Fijar volumen`) actualizan al instante sin esperar al siguiente ciclo.

---

## Requisitos

- **Windows 10 / 11**
- **SteelSeries GG** con **Sonar** habilitado (**modo Clásico**)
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
   Esto compila `sonar-volume-plugin.exe` en modo release e instala el paquete en:
   ```
   %AppData%\HotSpot\StreamDock\plugins\com.smazo.sonar-volume.sdPlugin
   ```
3. Cierra por completo y vuelve a abrir **VSD Craft / StreamDock**.
4. Busca la categoría **SteelSeries Sonar** y arrastra cualquiera de las 6 acciones a tu deck.

---

## Arquitectura

| Archivo | Responsabilidad |
| --- | --- |
| `src/main.rs` | Argumentos CLI (`-port`, `-pluginUUID`, `-registerEvent`), modo de diagnóstico `--test-sonar` y log en `%TEMP%\sonar-volume-plugin.log`. |
| `src/sonar.rs` | Descubre el puerto dinámico de Sonar vía `coreProps.json` → `/subApps`; envuelve volumen, mute, dispositivos, redirecciones y presets con redescubrimiento automático. |
| `src/audio.rs` | Integración con Windows Core Audio (`IMMDeviceEnumerator` + `IPolicyConfig::SetDefaultEndpoint`). |
| `src/render.rs` | Genera tarjetas SVG de 144×144 en Base64 y pasa GIFs animados sin alterarlos. |
| `src/streamdock.rs` | Cliente WebSocket para StreamDock con las 6 acciones, catálogo en vivo (`sendToPlugin` / `sendToPropertyInspector`) y polling inteligente. |

---

## Depuración

Prueba la conexión con Sonar, la detección de salida predeterminada y el renderizado SVG sin abrir StreamDock:

```powershell
.\target\release\sonar-volume-plugin.exe --test-sonar
Get-Content "$env:TEMP\sonar-volume-plugin.log"
```

---

## Licencia

Proyecto personal de código abierto. Siéntete libre de usarlo, modificarlo y adaptarlo a tu setup.
