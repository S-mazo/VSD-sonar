// Shared Property Inspector helpers: bilingual i18n (EN/ES), WebSocket, GIF-preserving picker, catalog fetch.

const DEFAULTS = {
  channel: "game",
  label: "",
  language: "auto",
  customIcon: "",
  fontFamily: "Segoe UI",
  fontWeight: "700",
  labelFontSize: 20,
  labelColor: "#ffffff",
  showBar: true,
  barStyle: "solid",
  barPosition: "bottom",
  barThickness: 14,
  barRadius: 7,
  barPadding: 12,
  barColor: "#ff5200",
  barColor2: "#00e5ff",
  barBgColor: "#22262e",
  showPercent: true,
  percentPosition: "center",
  percentFontSize: 38,
  percentColor: "#ffffff",
  showActiveBorder: true,
  activeBorderColor: "#00e5ff",
  muteColor: "#ff3b30",
  unmuteColor: "#22c55e",
  muteText: "MUTE",
  unmuteText: "ON",
  showMuteBorder: true,
  muteTintOpacity: 28,
  pollIntervalMs: 500,
  volumeMode: "set",
  targetVolume: 50,
  volumeStep: 5,
  redirectionChannel: "all",
  deviceId: "",
  secondaryDeviceId: "",
  deviceLabel: "",
  presetId: "",
  presetName: "",
  accentColor: "#ff5200"
};

const I18N = {
  en: {
    langSection: "Language",
    langLabel: "Interface language",
    langAuto: "Auto (StreamDock)",
    langEn: "English",
    langEs: "Español",
    channelSection: "Sonar Channel",
    channel: "Channel",
    label: "Label (optional)",
    labelPlaceholder: "e.g. Gaming",
    pollInterval: "Refresh (ms)",
    iconSection: "Custom Icon / GIF",
    pickIcon: "Choose image / GIF",
    clearIcon: "Clear",
    iconHint: "PNG, JPG, SVG or animated GIF. GIFs stay animated!",
    fontSection: "Typography",
    fontFamily: "Font family",
    labelFontSize: "Label font size",
    labelColor: "Label color",
    barSection: "Volume Bar",
    barStyle: "Bar style",
    styleSolid: "Solid",
    styleGradient: "Gradient",
    styleSegmented: "Segmented (10 bars)",
    barRadius: "Corner radius",
    barPadding: "Side margin (px)",
    barColor2: "Gradient color 2",
    showBar: "Show bar",
    position: "Position",
    posBottom: "Bottom",
    posTop: "Top",
    posLeft: "Left",
    posRight: "Right",
    posCenter: "Center",
    thickness: "Thickness (px)",
    activeColor: "Active color",
    bgColor: "Background color",
    percentSection: "Percentage",
    showPercent: "Show percentage",
    fontSize: "Font size",
    textColor: "Text color",
    statesSection: "States",
    showActiveBorder: "Border when default output",
    activeBorderColor: "Default border color",
    muteColor: "Mute color",
    unmuteColor: "Unmuted color",
    muteText: "Mute text",
    unmuteText: "Unmuted text",
    showMuteBorder: "Border when muted",
    muteTintOpacity: "Mute tint opacity (%)",
    accentColor: "Accent color",
    volumeSection: "Volume Action",
    volumeMode: "Mode",
    modeSet: "Set exact volume",
    modeAdjust: "Adjust by step (+/-)",
    targetVolume: "Target volume (%)",
    volumeStep: "Step (+/- %)",
    outputSection: "Playback Output",
    inputSection: "Microphone Input",
    redirectionChannel: "Sonar channel",
    allChannels: "All outputs",
    primaryDevice: "Primary device",
    secondaryDevice: "Toggle device (optional)",
    none: "— None —",
    refreshList: "Refresh Sonar list",
    presetSection: "Sonar Preset",
    preset: "Preset",
    loading: "Loading from Sonar..."
  },
  es: {
    langSection: "Idioma",
    langLabel: "Idioma de la interfaz",
    langAuto: "Auto (StreamDock)",
    langEn: "English",
    langEs: "Español",
    channelSection: "Canal de Sonar",
    channel: "Canal",
    label: "Etiqueta (opcional)",
    labelPlaceholder: "Ej: Juegos",
    pollInterval: "Actualización (ms)",
    iconSection: "Ícono / GIF personalizado",
    pickIcon: "Elegir imagen / GIF",
    clearIcon: "Quitar",
    iconHint: "PNG, JPG, SVG o GIF animado. ¡Los GIFs se mantienen animados!",
    fontSection: "Tipografía",
    fontFamily: "Fuente",
    labelFontSize: "Tamaño de etiqueta",
    labelColor: "Color de etiqueta",
    barSection: "Barra de volumen",
    barStyle: "Estilo de barra",
    styleSolid: "Sólida",
    styleGradient: "Degradado",
    styleSegmented: "Segmentada (10 bloques)",
    barRadius: "Redondeo de bordes",
    barPadding: "Margen lateral (px)",
    barColor2: "Color 2 (degradado)",
    showBar: "Mostrar barra",
    position: "Posición",
    posBottom: "Abajo",
    posTop: "Arriba",
    posLeft: "Izquierda",
    posRight: "Derecha",
    posCenter: "Centro",
    thickness: "Grosor (px)",
    activeColor: "Color activo",
    bgColor: "Color de fondo",
    percentSection: "Porcentaje",
    showPercent: "Mostrar porcentaje",
    fontSize: "Tamaño de fuente",
    textColor: "Color del texto",
    statesSection: "Estados",
    showActiveBorder: "Borde cuando es salida default",
    activeBorderColor: "Color borde default",
    muteColor: "Color en Mute",
    unmuteColor: "Color activo (ON)",
    muteText: "Texto en Mute",
    unmuteText: "Texto activo (ON)",
    showMuteBorder: "Borde al estar en Mute",
    muteTintOpacity: "Opacidad tinte Mute (%)",
    accentColor: "Color de acento",
    volumeSection: "Acción de volumen",
    volumeMode: "Modo",
    modeSet: "Fijar volumen exacto",
    modeAdjust: "Subir / bajar por pasos (+/-)",
    targetVolume: "Volumen objetivo (%)",
    volumeStep: "Paso (+/- %)",
    outputSection: "Salida de audio",
    inputSection: "Entrada de micrófono",
    redirectionChannel: "Canal de Sonar",
    allChannels: "Todas las salidas",
    primaryDevice: "Dispositivo principal",
    secondaryDevice: "Dispositivo para alternar (opcional)",
    none: "— Ninguno —",
    refreshList: "Actualizar lista de Sonar",
    presetSection: "Preset de Sonar",
    preset: "Preset",
    loading: "Cargando desde Sonar..."
  }
};

let ws = null;
let piUUID = null;
let actionUUID = "";
let appLanguage = "en";
let piSettings = { ...DEFAULTS };
let onCatalogCallback = null;
let onPopulateCallback = null;

function $(id) { return document.getElementById(id); }

function clampInt(val, min, max, fallback) {
  const n = parseInt(val, 10);
  if (Number.isNaN(n)) return fallback;
  return Math.max(min, Math.min(max, n));
}

function resolveLang() {
  if (piSettings.language === "es") return "es";
  if (piSettings.language === "en") return "en";
  return (appLanguage || "").toLowerCase().startsWith("es") ? "es" : "en";
}

function t(key) {
  const lang = resolveLang();
  return (I18N[lang] && I18N[lang][key]) || I18N.en[key] || key;
}

function applyI18n() {
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    if (key) el.textContent = t(key);
  });
  document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
    const key = el.getAttribute("data-i18n-placeholder");
    if (key) el.placeholder = t(key);
  });
}

function updateIconPreview() {
  const preview = $("iconPreview");
  if (!preview) return;
  if (piSettings.customIcon) {
    preview.src = piSettings.customIcon;
    preview.style.opacity = "1";
  } else {
    preview.removeAttribute("src");
    preview.style.opacity = "0.35";
  }
}

function saveSettings(readFn) {
  if (typeof readFn === "function") readFn();
  if ($("language")) piSettings.language = $("language").value;
  applyI18n();
  if (!ws || ws.readyState !== WebSocket.OPEN) return;
  ws.send(JSON.stringify({
    event: "setSettings",
    context: piUUID,
    payload: piSettings
  }));
}

function requestCatalog() {
  if (!ws || ws.readyState !== WebSocket.OPEN) return;
  ws.send(JSON.stringify({
    event: "sendToPlugin",
    action: actionUUID,
    context: piUUID,
    payload: { type: "fetchCatalog" }
  }));
}

function bindIconPicker(readFn) {
  const pickBtn = $("pickIconBtn");
  const clearBtn = $("clearIconBtn");
  const fileInput = $("iconFile");
  if (!pickBtn || !clearBtn || !fileInput) return;

  pickBtn.addEventListener("click", () => fileInput.click());
  clearBtn.addEventListener("click", () => {
    piSettings.customIcon = "";
    updateIconPreview();
    saveSettings(readFn);
  });

  fileInput.addEventListener("change", (event) => {
    const file = event.target.files && event.target.files[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = function () {
      const result = String(reader.result || "");
      // Preserve animated GIFs raw without drawing onto canvas!
      if (file.type === "image/gif" || result.startsWith("data:image/gif;")) {
        piSettings.customIcon = result;
        updateIconPreview();
        saveSettings(readFn);
        return;
      }
      const img = new Image();
      img.onload = function () {
        const canvas = document.createElement("canvas");
        canvas.width = 144;
        canvas.height = 144;
        const ctx = canvas.getContext("2d");
        const scale = Math.max(144 / img.width, 144 / img.height);
        const w = img.width * scale;
        const h = img.height * scale;
        ctx.drawImage(img, (144 - w) / 2, (144 - h) / 2, w, h);
        piSettings.customIcon = canvas.toDataURL("image/png");
        updateIconPreview();
        saveSettings(readFn);
      };
      img.src = result;
    };
    reader.readAsDataURL(file);
    event.target.value = "";
  });
}

function initPI(opts) {
  onPopulateCallback = opts.populate;
  onCatalogCallback = opts.onCatalog || null;
  const readFn = opts.read;

  const langSel = $("language");
  if (langSel) {
    langSel.addEventListener("change", () => saveSettings(readFn));
  }

  (opts.watchIds || []).forEach((id) => {
    const el = $(id);
    if (el) el.addEventListener("change", () => saveSettings(readFn));
  });

  bindIconPicker(readFn);

  const refreshBtn = $("refreshCatalogBtn");
  if (refreshBtn) {
    refreshBtn.addEventListener("click", () => requestCatalog());
  }

  applyI18n();
  updateIconPreview();
  if (typeof onPopulateCallback === "function") onPopulateCallback();

  window.connectElgatoStreamDeckSocket = function (inPort, inPIUUID, inRegisterEvent, inInfo, inActionInfo) {
    piUUID = inPIUUID;
    try {
      const infoObj = JSON.parse(inInfo);
      if (infoObj && infoObj.application && infoObj.application.language) {
        appLanguage = infoObj.application.language;
      }
    } catch (_) {}

    try {
      const actObj = JSON.parse(inActionInfo);
      if (actObj) {
        actionUUID = actObj.action || "";
        if (actObj.payload && actObj.payload.settings) {
          piSettings = { ...DEFAULTS, ...actObj.payload.settings };
        }
      }
    } catch (_) {}

    if (langSel) langSel.value = piSettings.language || "auto";
    applyI18n();
    updateIconPreview();
    if (typeof onPopulateCallback === "function") onPopulateCallback();

    ws = new WebSocket("ws://127.0.0.1:" + inPort);
    ws.onopen = function () {
      ws.send(JSON.stringify({ event: inRegisterEvent, uuid: inPIUUID }));
      ws.send(JSON.stringify({ event: "getSettings", context: inPIUUID }));
      if (typeof onCatalogCallback === "function") requestCatalog();
    };
    ws.onmessage = function (evt) {
      let data;
      try { data = JSON.parse(evt.data); } catch (_) { return; }
      if (data.event === "didReceiveSettings" && data.payload && data.payload.settings) {
        piSettings = { ...DEFAULTS, ...data.payload.settings };
        if (langSel) langSel.value = piSettings.language || "auto";
        applyI18n();
        updateIconPreview();
        if (typeof onPopulateCallback === "function") onPopulateCallback();
      } else if (
        data.event === "sendToPropertyInspector" &&
        data.payload &&
        data.payload.type === "catalog" &&
        typeof onCatalogCallback === "function"
      ) {
        onCatalogCallback(data.payload);
      }
    };
  };
  window.connectSocket = window.connectElgatoStreamDeckSocket;
}
