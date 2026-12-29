//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! Every Windows setting the app can change, one builder chain per setting: what it writes, how risky
//! it is, whether it is recommended and what the user reads. The operations are plain JSON because the
//! engine stores them next to the previous values, and that is what makes them restorable later.

use crate::nvidia;
use serde_json::{json, Value};

pub struct Tweak {
    pub id: &'static str,
    pub group: &'static str,
    pub risk: &'static str,
    pub recommended: bool,
    pub reboot: &'static str,
    pub es: [&'static str; 2],
    pub en: [&'static str; 2],
    pub ops: Vec<Value>,
}

pub const GROUPS: &[(&str, &str, &str)] = &[
    ("power", "Energía y procesador", "Power and processor"),
    ("input", "Respuesta", "Responsiveness"),
    ("gpu", "Gráfica y pantalla", "Graphics and display"),
    ("network", "Internet", "Internet"),
    ("system", "Escritorio de Windows", "Windows desktop"),
    ("services", "Programas en segundo plano", "Background programs"),
    ("nags", "Anuncios y avisos", "Ads and nags"),
];

// Registry locations used more than once.
const GAME_BAR: &str = r"HKCU\Software\Microsoft\GameBar";
const GAME_CONFIG: &str = r"HKCU\System\GameConfigStore";
const MOUSE: &str = r"HKCU\Control Panel\Mouse";
const MULTIMEDIA: &str = r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile";
const MULTIMEDIA_GAMES: &str = r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games";
const CONTENT: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
const SYSTEM_POLICY: &str = r"HKLM\SOFTWARE\Policies\Microsoft\Windows\System";
const EDGE_POLICY: &str = r"HKLM\SOFTWARE\Policies\Microsoft\Edge";

// Power plan subgroups and settings, as `powercfg /query` lists them.
const PROCESSOR: &str = "54533251-82be-4824-96c1-47b60b740d00";
const UNPARKED_CORES: &str = "0cc5b647-c1df-4637-891a-dec35c318583";
const MINIMUM_STATE: &str = "893dee8e-2bef-41e0-89c6-b55d0929964c";
const USB: &str = "2a737441-1930-4402-8d77-b2bebba308a3";
const USB_SUSPEND: &str = "48e6b7a6-50f5-4782-a5d4-53bb8f07e226";
const PCIE: &str = "501a4d13-42af-4429-9fd1-a8218c268e20";
const PCIE_LINK_SAVING: &str = "ee12f906-d277-404b-b6da-e5fa1a576df5";

// Service start types.
const ON_DEMAND: u32 = 3;
const DISABLED: u32 = 4;

/// A new setting starts safe, not recommended and effective at once; the chain says what differs.
fn setting(group: &'static str, id: &'static str) -> Tweak {
    Tweak { id, group, risk: "safe", recommended: false, reboot: "none", es: [""; 2], en: [""; 2], ops: Vec::new() }
}

impl Tweak {
    fn recommended(mut self) -> Self {
        self.recommended = true;
        self
    }

    fn advanced(mut self) -> Self {
        self.risk = "advanced";
        self
    }

    fn after_sign_in(mut self) -> Self {
        self.reboot = "relogin";
        self
    }

    fn after_restart(mut self) -> Self {
        self.reboot = "restart";
        self
    }

    fn es(mut self, title: &'static str, text: &'static str) -> Self {
        self.es = [title, text];
        self
    }

    fn en(mut self, title: &'static str, text: &'static str) -> Self {
        self.en = [title, text];
        self
    }

    fn op(mut self, op: Value) -> Self {
        self.ops.push(op);
        self
    }

    fn number(self, key: &str, name: &str, value: u32) -> Self {
        self.op(json!({ "kind": "reg", "key": key, "name": name, "type": "dword", "value": value }))
    }

    fn text(self, key: &str, name: &str, value: &str) -> Self {
        self.op(json!({ "kind": "reg", "key": key, "name": name, "type": "sz", "value": value }))
    }

    /// A global setting of the NVIDIA driver.
    fn driver(self, id: u32, value: u32) -> Self {
        self.op(json!({ "kind": "nvdrs", "id": id, "value": value }))
    }

    fn service(self, name: &str, start: u32) -> Self {
        self.op(json!({ "kind": "service", "name": name, "start": start }))
    }

    /// The same value plugged in and on battery; on laptops the engine leaves the battery one alone.
    fn plan_value(self, subgroup: &str, setting: &str, value: u32) -> Self {
        self.op(json!({ "kind": "powerSetting", "sub": subgroup, "setting": setting, "ac": value, "dc": value }))
    }
}

pub fn tweaks() -> Vec<Tweak> {
    vec![
        setting("power", "power-plan")
            .recommended()
            .es("Plan de energía para jugar", "El procesador mantiene la velocidad en vez de bajar entre fotogramas. Gasta y calienta un poco más.")
            .en("Power plan for gaming", "The processor keeps its speed instead of slowing down between frames. It uses a bit more power and runs warmer.")
            .op(json!({ "kind": "plan" })),
        setting("system", "game-mode")
            .recommended()
            .es("Modo Juego", "El propio Windows aparta actualizaciones y mantenimiento mientras tienes un juego delante.")
            .en("Game Mode", "Windows itself keeps updates and maintenance out of the way while a game is in front.")
            .number(GAME_BAR, "AutoGameModeEnabled", 1)
            .number(GAME_BAR, "AllowAutoGameMode", 1),
        setting("system", "game-dvr")
            .recommended()
            .after_sign_in()
            .es("Sin grabación automática", "La barra de juegos de Xbox no graba tus partidas por su cuenta. Puedes seguir grabando cuando tú quieras.")
            .en("No automatic recording", "The Xbox Game Bar does not record your matches by itself. You can still record whenever you want.")
            .number(GAME_CONFIG, "GameDVR_Enabled", 0)
            .number(r"HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", 0),
        setting("system", "menu-delay")
            .recommended()
            .after_sign_in()
            .es("Menús sin pausa", "Los submenús de Windows salen en cuanto pasas el ratón.")
            .en("Menus without a pause", "Windows submenus open as soon as you point at them.")
            .text(r"HKCU\Control Panel\Desktop", "MenuShowDelay", "0"),
        setting("gpu", "windowed-flip")
            .recommended()
            .after_sign_in()
            .es("Mejor modo ventana", "Los juegos DirectX 10 y 11 en ventana o sin bordes responden casi como a pantalla completa y pueden usar FreeSync o G-Sync.")
            .en("Better windowed mode", "DirectX 10 and 11 games in a window or borderless respond almost like full screen and can use FreeSync or G-Sync.")
            .op(json!({ "kind": "dxFlag", "flag": "SwapEffectUpgradeEnable", "value": "1" })),
        setting("system", "startup-delay")
            .recommended()
            .es("Inicio de sesión más rápido", "Tus programas de inicio se abren sin la espera que Windows les pone.")
            .en("Faster sign-in", "Your startup programs open without the wait Windows gives them.")
            .number(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize", "StartupDelayInMSec", 0),
        setting("input", "mouse-precision")
            .recommended()
            .after_sign_in()
            .es("Ratón sin aceleración", "La mira recorre siempre la misma distancia, muevas la mano rápido o despacio.")
            .en("Mouse without acceleration", "Your aim always travels the same distance, whether your hand moves fast or slow.")
            .text(MOUSE, "MouseSpeed", "0")
            .text(MOUSE, "MouseThreshold1", "0")
            .text(MOUSE, "MouseThreshold2", "0"),
        setting("input", "foreground-boost")
            .recommended()
            .es("La ventana activa primero", "Windows reparte el procesador en turnos cortos y le da más a lo que tienes delante.")
            .en("Active window first", "Windows shares the processor in short turns and gives more of it to what is in front.")
            .number(r"HKLM\SYSTEM\CurrentControlSet\Control\PriorityControl", "Win32PrioritySeparation", 0x26),
        setting("input", "mmcss-games")
            .recommended()
            .after_restart()
            .es("Más recursos para los juegos", "El planificador multimedia de Windows guarda menos procesador para otras tareas y pone los juegos por delante.")
            .en("More resources for games", "The Windows multimedia scheduler holds back less processor for other tasks and puts games ahead.")
            .number(MULTIMEDIA, "SystemResponsiveness", 10)
            .number(MULTIMEDIA_GAMES, "GPU Priority", 8)
            .number(MULTIMEDIA_GAMES, "Priority", 6)
            .text(MULTIMEDIA_GAMES, "Scheduling Category", "High")
            .text(MULTIMEDIA_GAMES, "SFIO Priority", "High"),
        setting("network", "network-throttling")
            .advanced()
            .after_restart()
            .es("Red sin límite con audio", "Quita el tope que Windows pone a la red mientras suena algo. En algunos PC empeora la conexión: úsalo solo si notas ese problema.")
            .en("No network limit with audio", "Removes the cap Windows puts on the network while something plays. On some PCs it makes the connection worse: use it only if you notice that problem.")
            .number(MULTIMEDIA, "NetworkThrottlingIndex", u32::MAX),
        setting("network", "nagle")
            .advanced()
            .after_restart()
            .es("Envío inmediato de paquetes", "Los mensajes pequeños no esperan a juntarse. Puede ayudar en juegos que usan TCP, pero con Wi-Fi puede bajar la velocidad.")
            .en("Immediate packet sending", "Small messages do not wait to be grouped. It can help games that use TCP, but it can lower speed on Wi-Fi.")
            .op(json!({ "kind": "tcpInterfaces" })),
        setting("network", "nic-power")
            .advanced()
            .after_restart()
            .es("Adaptador de red siempre despierto", "Apaga el ahorro de energía de Ethernet y Wi-Fi. Puede evitar picos de ping; con algunos controladores provoca cortes.")
            .en("Network adapter always awake", "Turns off Ethernet and Wi-Fi power saving. It can avoid ping spikes; with some drivers it causes drops.")
            .op(json!({ "kind": "nic" })),
        setting("network", "delivery-optimization")
            .recommended()
            .es("No repartir actualizaciones", "Tu PC deja de enviar actualizaciones de Windows a otros equipos y no te gasta la subida.")
            .en("Do not share updates", "Your PC stops sending Windows updates to other computers and using up your upload.")
            .number(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", "DODownloadMode", 0),
        setting("gpu", "hags")
            .after_restart()
            .es("Programación de GPU por hardware", "La gráfica organiza su propia memoria. En unos juegos ayuda y en otros no: compruébalo midiendo.")
            .en("Hardware GPU scheduling", "The graphics card organizes its own memory. It helps some games and not others: measure to find out.")
            .number(r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode", 2),
        setting("system", "visual-effects")
            .advanced()
            .after_sign_in()
            .es("Windows sin adornos", "Sin animaciones ni sombras. Se nota en PC modestos, a cambio de un aspecto más simple.")
            .en("Windows without decoration", "No animations or shadows. Noticeable on modest PCs, in exchange for a plainer look.")
            .number(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects", "VisualFXSetting", 2),
        setting("input", "timer-resolution")
            .advanced()
            .after_restart()
            .es("Reloj preciso para todo el sistema", "En Windows 11, cuando un programa pide un reloj más fino vuelve a valer para todos. Gasta algo más de procesador.")
            .en("Precise clock for the whole system", "On Windows 11, when a program asks for a finer clock it applies to every program again. It uses a bit more processor.")
            .number(r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\kernel", "GlobalTimerResolutionRequests", 1),
        setting("services", "telemetry")
            .recommended()
            .after_restart()
            .es("Sin datos de diagnóstico", "Windows deja de recopilar y enviar datos de uso a Microsoft.")
            .en("No diagnostic data", "Windows stops collecting usage data and sending it to Microsoft.")
            .service("DiagTrack", DISABLED)
            .service("dmwappushservice", DISABLED)
            .number(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection", "AllowTelemetry", 0),
        setting("system", "background-apps")
            .recommended()
            .after_sign_in()
            .es("Apps de la Tienda cerradas de verdad", "Dejan de trabajar cuando no las usas. Algunas no avisarán hasta que las abras.")
            .en("Store apps really closed", "They stop working when you are not using them. Some will not notify you until you open them.")
            .number(r"HKCU\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications", "GlobalUserDisabled", 1)
            .number(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Search", "BackgroundAppGlobalToggle", 0),
        setting("gpu", "fullscreen-dvr-policy")
            .after_sign_in()
            .es("Pantalla completa exclusiva", "Los juegos antiguos (DirectX 9 a 11) toman el control directo de la pantalla. Cambiar de ventana será más lento.")
            .en("Exclusive full screen", "Older games (DirectX 9 to 11) take direct control of the display. Switching windows gets slower.")
            .number(GAME_CONFIG, "GameDVR_FSEBehaviorMode", 2)
            .number(GAME_CONFIG, "GameDVR_HonorUserFSEBehaviorMode", 1)
            .number(GAME_CONFIG, "GameDVR_DXGIHonorFSEWindowsCompatible", 1),
        setting("network", "qos-games")
            .after_restart()
            .es("Permitir prioridad de red por juego", "Hace que las marcas de prioridad de cada juego funcionen fuera de una red de empresa. Solo sirve si tu router las respeta.")
            .en("Allow network priority per game", "Makes each game's priority marks work outside a company network. Only useful if your router honours them.")
            .text(r"HKLM\SYSTEM\CurrentControlSet\Services\Tcpip\QoS", "Do not use NLA", "1"),
        setting("gpu", "mpo-off")
            .advanced()
            .after_restart()
            .es("Arreglar parpadeos con varios monitores", "Apaga una función de pantalla (MPO) que en algunos PC causa parpadeos o cortes a negro. Úsalo solo si te pasa.")
            .en("Fix flicker with several monitors", "Turns off a display feature (MPO) that causes flicker or black flashes on some PCs. Use it only if that happens to you.")
            .number(r"HKLM\SOFTWARE\Microsoft\Windows\Dwm", "OverlayTestMode", 5),
        setting("services", "sysmain")
            .advanced()
            .after_restart()
            .es("Sin precarga de programas", "Windows no adelanta la lectura de lo que sueles abrir. Puede ayudar con disco duro y poca RAM; con SSD no se nota.")
            .en("No program preloading", "Windows does not read ahead what you usually open. It can help with a hard disk and little RAM; on an SSD you will not notice.")
            .service("SysMain", DISABLED),
        setting("services", "search-indexer")
            .advanced()
            .after_restart()
            .es("Búsqueda solo cuando haga falta", "El índice de archivos arranca si algo lo pide, no con Windows. Buscar puede tardar más.")
            .en("Search only when needed", "The file index starts when something asks for it, not with Windows. Searching can take longer.")
            .service("WSearch", ON_DEMAND),
        setting("services", "xbox-services")
            .advanced()
            .after_restart()
            .es("Xbox solo cuando haga falta", "Los servicios de Xbox esperan a que un juego de Xbox o Game Pass los necesite.")
            .en("Xbox only when needed", "Xbox services wait until an Xbox or Game Pass game needs them.")
            .service("XblAuthManager", ON_DEMAND)
            .service("XblGameSave", ON_DEMAND)
            .service("XboxNetApiSvc", ON_DEMAND)
            .service("XboxGipSvc", ON_DEMAND),
        setting("power", "core-parking")
            .advanced()
            .es("Núcleos siempre activos", "El procesador no descansa nunca. Da más calor y en portátiles, Intel híbridos y algunos Ryzen X3D puede BAJAR los FPS.")
            .en("Cores always active", "The processor never rests. It runs hotter, and on laptops, hybrid Intel and some Ryzen X3D it can LOWER FPS.")
            .plan_value(PROCESSOR, UNPARKED_CORES, 100)
            .plan_value(PROCESSOR, MINIMUM_STATE, 100),
        setting("power", "usb-pcie")
            .recommended()
            .es("USB y gráfica sin pausas", "Windows no pone en reposo los puertos USB ni la conexión de la gráfica.")
            .en("USB and graphics without pauses", "Windows does not put USB ports or the graphics card's link to sleep.")
            .plan_value(USB, USB_SUSPEND, 0)
            .plan_value(PCIE, PCIE_LINK_SAVING, 0),
        setting("power", "power-throttling")
            .advanced()
            .after_restart()
            .es("No frenar programas en segundo plano", "Windows deja de reducirles el procesador. En portátil la batería dura menos.")
            .en("Do not slow background programs", "Windows stops cutting back their processor time. Laptop batteries last less.")
            .number(r"HKLM\SYSTEM\CurrentControlSet\Control\Power\PowerThrottling", "PowerThrottlingOff", 1),
        setting("gpu", "gpu-ulps")
            .advanced()
            .after_restart()
            .es("AMD Radeon sin reposo profundo", "La gráfica no se duerme del todo, lo que puede evitar cortes a negro al cambiar de ventana.")
            .en("AMD Radeon without deep sleep", "The graphics card never sleeps completely, which can avoid black flashes when switching windows.")
            .op(json!({ "kind": "displayValue", "name": "EnableUlps", "value": 0 })),
        // Microsoft Support, "Options to optimize gaming performance in Windows 11"; the value is documented in
        // learn.microsoft.com/windows/security/hardware-security/enable-virtualization-based-protection-of-code-integrity
        setting("power", "memory-integrity-off")
            .advanced()
            .after_restart()
            .es("Apagar Integridad de memoria", "Puede dar algunos FPS en procesadores modestos, pero QUITA una protección de Windows contra programas maliciosos.")
            .en("Turn off Memory integrity", "It can give a few FPS on modest processors, but it REMOVES a Windows protection against malicious programs.")
            .number(r"HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity", "Enabled", 0),
        // learn.microsoft.com/windows/client-management/mdm/policy-csp-newsandinterests
        setting("services", "widgets-off")
            .recommended()
            .after_sign_in()
            .es("Sin panel de widgets", "Desaparecen las noticias y el tiempo de la barra de tareas, y lo que abren por detrás.")
            .en("No widgets board", "News and weather disappear from the taskbar, along with what they run behind the scenes.")
            .number(r"HKLM\SOFTWARE\Policies\Microsoft\Dsh", "AllowNewsAndInterests", 0),
        // learn.microsoft.com/deployedge/microsoft-edge-policies
        setting("services", "edge-background-off")
            .es("Edge cerrado de verdad", "Edge no se abre con Windows ni sigue vivo al cerrarlo. Mostrará «administrado por tu organización».")
            .en("Edge really closed", "Edge does not open with Windows or stay alive when closed. It will say \"managed by your organization\".")
            .number(EDGE_POLICY, "StartupBoostEnabled", 0)
            .number(EDGE_POLICY, "BackgroundModeEnabled", 0),
        // learn.microsoft.com/windows/win32/search/-search-3x-wds-extidx-overview
        setting("services", "search-indexer-off")
            .advanced()
            .after_restart()
            .es("Índice de búsqueda apagado", "Menos lecturas de disco, pero buscar archivos desde Inicio será bastante más lento.")
            .en("Search index off", "Fewer disk reads, but finding files from Start gets much slower.")
            .service("WSearch", DISABLED),
        // Settings > Personalization > Colors > Transparency effects
        setting("gpu", "transparency-off")
            .es("Windows sin transparencias", "Barra de tareas y menús opacos, con algo menos de trabajo para la gráfica.")
            .en("Windows without transparency", "Opaque taskbar and menus, with a little less work for the graphics card.")
            .number(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "EnableTransparency", 0),
        // ---- 2.0: ads and nags
        setting("nags", "ads-off")
            .recommended()
            .es("Windows sin anuncios", "Quita las sugerencias de Inicio, de Ajustes y de la pantalla de bloqueo, y que se instalen apps solas.")
            .en("Windows without ads", "Removes suggestions from Start, Settings and the lock screen, and stops apps installing themselves.")
            .number(CONTENT, "SilentInstalledAppsEnabled", 0)
            .number(CONTENT, "SystemPaneSuggestionsEnabled", 0)
            .number(CONTENT, "SoftLandingEnabled", 0)
            .number(CONTENT, "SubscribedContent-338388Enabled", 0)
            .number(CONTENT, "SubscribedContent-338389Enabled", 0)
            .number(CONTENT, "SubscribedContent-353694Enabled", 0)
            .number(CONTENT, "SubscribedContent-353696Enabled", 0)
            .number(r"HKCU\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", 0),
        setting("nags", "setup-nags-off")
            .recommended()
            .es("Sin «termina de configurar tu PC»", "Windows deja de interrumpirte con esa pantalla azul y de pedirte opiniones.")
            .en("No \"finish setting up your PC\"", "Windows stops interrupting you with that blue screen and asking for feedback.")
            .number(r"HKCU\Software\Microsoft\Windows\CurrentVersion\UserProfileEngagement", "ScoobeSystemSettingEnabled", 0)
            .number(r"HKCU\Software\Microsoft\Siuf\Rules", "NumberOfSIUFInPeriod", 0),
        setting("nags", "bing-search-off")
            .after_sign_in()
            .es("Buscador sin internet", "El buscador de Inicio solo busca en tu PC. Abre antes y no consulta Bing con cada letra.")
            .en("Search without the internet", "The Start search only looks in your PC. It opens faster and does not ask Bing at every letter.")
            .number(r"HKCU\Software\Policies\Microsoft\Windows\Explorer", "DisableSearchBoxSuggestions", 1),
        // learn.microsoft.com/windows/client-management/mdm/policy-csp-windowsai
        setting("nags", "copilot-recall-off")
            .after_sign_in()
            .es("Sin Copilot ni Recall", "Windows no guarda capturas de tu pantalla ni deja el asistente preparado en segundo plano.")
            .en("No Copilot or Recall", "Windows does not save snapshots of your screen or keep the assistant ready in the background.")
            .number(r"HKCU\Software\Policies\Microsoft\Windows\WindowsCopilot", "TurnOffWindowsCopilot", 1)
            .number(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsAI", "DisableAIDataAnalysis", 1),
        setting("nags", "activity-history-off")
            .es("Sin historial de actividad", "Windows no apunta qué programas y archivos abres ni lo envía a tu cuenta.")
            .en("No activity history", "Windows does not log which programs and files you open or send it to your account.")
            .number(SYSTEM_POLICY, "PublishUserActivities", 0)
            .number(SYSTEM_POLICY, "UploadUserActivities", 0),
        // ---- 2.0: nothing interrupts a match
        setting("input", "sticky-keys-off")
            .recommended()
            .after_sign_in()
            .es("Sin ventana de teclas especiales", "Pulsar Mayús cinco veces ya no saca un aviso en plena partida.")
            .en("No sticky keys pop-up", "Pressing Shift five times no longer opens a warning in the middle of a match.")
            .text(r"HKCU\Control Panel\Accessibility\StickyKeys", "Flags", "506")
            .text(r"HKCU\Control Panel\Accessibility\Keyboard Response", "Flags", "122")
            .text(r"HKCU\Control Panel\Accessibility\ToggleKeys", "Flags", "58"),
        setting("input", "keyboard-fast")
            .after_sign_in()
            .es("Teclado más rápido", "Al mantener una tecla, la repetición empieza antes y va más deprisa.")
            .en("Faster keyboard", "When you hold a key, repeating starts sooner and runs faster.")
            .text(r"HKCU\Control Panel\Keyboard", "KeyboardDelay", "0")
            .text(r"HKCU\Control Panel\Keyboard", "KeyboardSpeed", "31"),
        setting("input", "game-bar-button-off")
            .es("El botón del mando no abre la barra", "El botón Xbox del mando deja de sacar la barra de juegos encima de la partida.")
            .en("Controller button does not open the bar", "The Xbox button stops opening the Game Bar over your match.")
            .number(GAME_BAR, "UseNexusForGameBarEnabled", 0),
        setting("services", "no-auto-reboot")
            .es("Windows no reinicia solo", "Las actualizaciones se instalan, pero no reinician el PC mientras tienes la sesión abierta.")
            .en("Windows does not restart by itself", "Updates still install, but the PC is not restarted while you are signed in.")
            .number(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU", "NoAutoRebootWithLoggedOnUsers", 1),
        setting("services", "drivers-from-update-off")
            .advanced()
            .es("Windows Update sin drivers", "Windows no cambia el driver de tu gráfica por uno más viejo. Los actualizas tú.")
            .en("Windows Update without drivers", "Windows does not swap your graphics driver for an older one. You update them yourself.")
            .number(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate", "ExcludeWUDriversInQualityUpdate", 1),
        // ---- 2.0: screen, disk and power
        setting("gpu", "vrr-windowed")
            .es("Frecuencia variable en ventana", "G-Sync y FreeSync también en juegos antiguos en ventana: menos cortes en la imagen.")
            .en("Variable refresh in a window", "G-Sync and FreeSync in older windowed games too: less tearing.")
            .op(json!({ "kind": "dxFlag", "flag": "VRROptimizeEnable", "value": "1" })),
        setting("power", "disk-sleep-off")
            .es("El disco no se duerme", "Un disco duro apagado tarda segundos en despertar, y el juego se congela mientras.")
            .en("The disk does not sleep", "A sleeping hard drive takes seconds to wake up, and the game freezes meanwhile.")
            .plan_value("0012ee47-9041-4b5d-9b77-535fba8b1442", "6738e2c4-e8a5-4a42-b16a-e040e769756e", 0),
        setting("network", "wifi-power-max")
            .es("Wi-Fi a plena potencia", "El Wi-Fi no ahorra energía: menos picos de ping al jugar por inalámbrico.")
            .en("Wi-Fi at full power", "Wi-Fi does not save energy: fewer ping spikes when playing wireless.")
            .plan_value("19cbb8fa-5279-450e-9fac-8a3d5fedd0c1", "12bbebe6-58d6-4636-95bb-3217ef867c1a", 0),
        setting("system", "ntfs-last-access")
            .after_restart()
            .es("Disco sin apuntes de más", "Windows deja de escribir la fecha de cada archivo que un juego lee.")
            .en("Disk without extra notes", "Windows stops writing a date for every file a game reads.")
            .number(r"HKLM\SYSTEM\CurrentControlSet\Control\FileSystem", "NtfsDisableLastAccessUpdate", 0x8000_0001),
        setting("system", "fast-startup-off")
            .es("Apagado de verdad", "Al apagar, el PC se apaga del todo y arranca limpio. Quita fallos que se arrastran días.")
            .en("A real shutdown", "Shutting down really shuts the PC down and it starts clean. Clears glitches that last for days.")
            .number(r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power", "HiberbootEnabled", 0),
        setting("services", "leftover-services")
            .after_restart()
            .es("Servicios que nadie usa", "Fax, mapas sin conexión, modo tienda, registro remoto y compartir música quedan parados.")
            .en("Services nobody uses", "Fax, offline maps, store demo mode, remote registry and music sharing stay stopped.")
            .service("MapsBroker", ON_DEMAND)
            .service("Fax", ON_DEMAND)
            .service("WMPNetworkSvc", ON_DEMAND)
            .service("RetailDemo", DISABLED)
            .service("RemoteRegistry", DISABLED),
        setting("services", "error-reporting-off")
            .es("Sin informes de errores", "Cuando un juego se cierra solo, Windows no prepara ni envía un informe que ocupa el disco.")
            .en("No error reports", "When a game crashes, Windows does not build and send a report that keeps the disk busy.")
            .number(r"HKLM\SOFTWARE\Microsoft\Windows\Windows Error Reporting", "Disabled", 1),
        setting("services", "print-spooler-off")
            .advanced()
            .after_restart()
            .es("Sin servicio de impresión", "Solo si nunca imprimes: sin él no funciona ninguna impresora, ni «Imprimir a PDF».")
            .en("No print service", "Only if you never print: without it no printer works, not even \"Print to PDF\".")
            .service("Spooler", DISABLED),
        // ---- 2.0: NVIDIA driver settings (hidden on other cards)
        setting("gpu", "nv-power-max")
            .es("NVIDIA: máximo rendimiento", "La gráfica no baja su velocidad entre imágenes. Gasta y calienta más, también en el escritorio.")
            .en("NVIDIA: maximum performance", "The card does not slow down between frames. More power and heat, on the desktop too.")
            .driver(nvidia::POWER_MODE, 1),
        setting("gpu", "nv-shader-cache")
            .recommended()
            .es("NVIDIA: caché de sombreadores sin límite", "Lo que el juego ya preparó una vez no se vuelve a preparar: menos tirones.")
            .en("NVIDIA: unlimited shader cache", "What the game prepared once is not prepared again: less stutter.")
            .driver(nvidia::SHADER_CACHE, u32::MAX),
        setting("gpu", "nv-low-latency")
            .es("NVIDIA: baja latencia", "Solo una imagen en espera: el ratón responde antes cuando la gráfica va al límite.")
            .en("NVIDIA: low latency", "Only one frame waiting: the mouse responds sooner when the card is at its limit.")
            .driver(nvidia::PRERENDERED, 1),
        setting("gpu", "nv-texture-perf")
            .es("NVIDIA: texturas ligeras", "Filtrado de texturas en «Alto rendimiento». Algún FPS más; superficies lejanas algo menos nítidas.")
            .en("NVIDIA: light textures", "Texture filtering on \"High performance\". A few more FPS; distant surfaces a bit less sharp.")
            .driver(nvidia::TEXTURE_QUALITY, 0x14),
        setting("gpu", "nv-threaded")
            .es("NVIDIA: OpenGL en varios núcleos", "Reparte el trabajo de juegos OpenGL, como Minecraft, entre varios núcleos.")
            .en("NVIDIA: multi-core OpenGL", "Spreads the work of OpenGL games such as Minecraft over several cores.")
            .driver(nvidia::THREADED, 1),
    ]
}

/// Tweaks that cost battery or heat on a laptop: not recommended there by default.
pub const LAPTOP_CAUTION: &[&str] = &["power-throttling"];

/// Settings older versions applied to everybody (quick start turned the whole catalog on) that can make
/// the connection, FPS or security worse. The page offers to undo them in one click.
pub const REVIEW: &[&str] = &[
    "network-throttling", "nagle", "nic-power", "qos-games", "core-parking", "power-throttling", "timer-resolution", "fullscreen-dvr-policy", "memory-integrity-off",
];

/// Dual-chiplet Ryzen X3D: games must stay on the chiplet with the big cache, which Windows only does
/// by parking the other one, and that needs the Balanced plan. A performance plan lowers FPS there.
pub fn needs_balanced_plan(cpu: &str) -> bool {
    let c = cpu.to_uppercase();
    ["7900X3D", "7950X3D", "9900X3D", "9950X3D", "7945HX3D", "9955HX3D"].iter().any(|m| c.contains(m))
}

/// Is this optimization right for this PC without the user having to think about it?
pub fn recommended_here(t: &Tweak, laptop: bool, cpu: &str) -> bool {
    t.recommended && !(laptop && LAPTOP_CAUTION.contains(&t.id)) && !(t.id == "power-plan" && needs_balanced_plan(cpu))
}

/// Did an older version write this game's settings? Those forced a permanent High priority on the
/// executable's name (for javaw.exe, on every Java program) and disabled fullscreen optimizations.
pub fn outdated_game_ops(ops: &[Value]) -> bool {
    ops.iter().any(|o| {
        let key = o["op"]["key"].as_str().unwrap_or("");
        key.contains("Image File Execution Options") || key.contains("AppCompatFlags")
    })
}

/// Games protected by a kernel anti-cheat (Vanguard, Easy Anti-Cheat, BattlEye, Ricochet, GameGuard).
const ANTI_CHEAT: &[&str] = &[
    "valorant", "valorant-win64-shipping", "league of legends", "fortniteclient-win64-shipping", "r5apex", "r5apex_dx12", "cod", "blackops6", "modernwarfare",
    "warzone", "overwatch", "rainbowsix", "rainbowsix_vulkan", "discovery", "marvel-win64-shipping", "tslgame", "escapefromtarkov", "destiny2", "rustclient",
    "deadbydaylight-win64-shipping", "helldivers2", "bf2042", "fallguys_client", "paladins", "smite", "gta5", "gta5_enhanced",
];

/// Is this executable protected by an anti-cheat?
pub fn anti_cheat(exe: &str) -> bool {
    let lower = exe.to_lowercase();
    let stem = lower.strip_suffix(".exe").unwrap_or(&lower);
    ANTI_CHEAT.contains(&stem)
}

const QOS: &str = "HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\QoS\\Bear Performance ";

/// Per-game changes: high-performance GPU + flip model and, if asked, a QoS policy marking its traffic
/// DSCP 46 (`dscp`; opt-in, it only helps on routers and Wi-Fi that honour it). Nothing is written on
/// the executable itself, so anti-cheats have nothing to complain about.
pub fn game_ops(path: &str, dscp: bool) -> Vec<Value> {
    let exe = path.rsplit('\\').next().unwrap_or(path);
    let clean: String = exe.chars().map(|c| if c.is_alphanumeric() || "_.- ".contains(c) { c } else { '_' }).take(80).collect();
    let qos = format!("{QOS}{clean}");
    let policy = |name: &str, value: &str| json!({ "kind": "reg", "key": qos, "name": name, "type": "sz", "value": value, "cleanup": true });
    let mut ops = vec![
        json!({ "kind": "gameGpu", "path": path }),
    ];
    if dscp {
        ops.extend([
            policy("Version", "1.0"), policy("Application Name", exe), policy("Protocol", "*"),
            policy("Local Port", "*"), policy("Local IP", "*"), policy("Local IP Prefix Length", "*"),
            policy("Remote Port", "*"), policy("Remote IP", "*"), policy("Remote IP Prefix Length", "*"),
            policy("DSCP Value", "46"), policy("Throttle Rate", "-1"),
        ]);
    }
    ops
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn games_never_get_a_permanent_priority() {
        assert!(anti_cheat("VALORANT-Win64-Shipping.exe"));
        assert!(!anti_cheat("cs2.exe"));
        let wrap = |ops: Vec<Value>| ops.into_iter().map(|op| json!({ "op": op })).collect::<Vec<_>>();
        assert!(!outdated_game_ops(&wrap(game_ops("C:\\G\\javaw.exe", true))));
        let old = json!({ "op": { "kind": "reg", "key": "HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Image File Execution Options\\javaw.exe\\PerfOptions" } });
        assert!(outdated_game_ops(&[old]));
    }

    #[test]
    fn nothing_to_review_is_ever_recommended() {
        let all = tweaks();
        for id in REVIEW {
            let t = all.iter().find(|t| t.id == *id).unwrap_or_else(|| panic!("unknown {id}"));
            assert!(!t.recommended, "{id}");
            for p in crate::profiles::PROFILES {
                assert!(!p.tweaks.contains(id), "{} applies {id}", p.id);
            }
        }
    }

    #[test]
    fn dual_chiplet_x3d_keeps_the_balanced_plan() {
        let all = tweaks();
        let plan = all.iter().find(|t| t.id == "power-plan").unwrap();
        assert!(!recommended_here(plan, false, "AMD Ryzen 9 7950X3D 16-Core Processor"));
        assert!(recommended_here(plan, false, "AMD Ryzen 7 7800X3D 8-Core Processor"));
    }

    #[test]
    fn dscp_is_opt_in() {
        let has_qos = |ops: &[Value]| ops.iter().any(|o| o["key"].as_str().unwrap_or("").contains("QoS"));
        assert!(!has_qos(&game_ops("C:\\G\\a.exe", false)));
        assert!(has_qos(&game_ops("C:\\G\\a.exe", true)));
    }

    #[test]
    fn ids_are_unique_and_risky_ones_are_not_recommended() {
        let all = tweaks();
        let mut ids: Vec<&str> = all.iter().map(|t| t.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), all.len());
        for id in ["hags", "fullscreen-dvr-policy", "qos-games"] {
            assert!(!all.iter().find(|t| t.id == id).unwrap().recommended, "{id}");
        }
    }
}
