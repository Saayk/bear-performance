//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! One-click repairs with Windows' own tools. Each one says what it does, when to use it and what
//! happens meanwhile. Long ones open a window where Windows shows its own progress.

use crate::native;
use crate::sys::{self, Res};
use serde_json::{json, Value};

enum Action {
    /// Runs quietly and answers when done.
    Quiet(&'static str),
    /// Opens a console that shows the progress and waits for a key.
    Window(&'static str),
    /// Opens a Windows tool.
    Tool(&'static str),
}
use Action::*;

struct Fix {
    id: &'static str,
    icon: &'static str,
    /// Title, what it does, when to use it, what happens.
    es: [&'static str; 4],
    en: [&'static str; 4],
    action: Action,
}

const FIXES: &[Fix] = &[
    Fix {
        id: "system-files", icon: "shield",
        es: ["Reparar Windows", "Descarga y sustituye los archivos de Windows que estén dañados (DISM y SFC).", "Windows se cierra solo, da errores raros o los juegos no abren.", "Tarda entre 10 y 30 minutos. Puedes seguir usando el PC."],
        en: ["Repair Windows", "Downloads and replaces damaged Windows files (DISM and SFC).", "Windows crashes, shows odd errors or games will not open.", "Takes 10 to 30 minutes. You can keep using the PC."],
        action: Window("DISM.exe /Online /Cleanup-Image /RestoreHealth & sfc.exe /scannow"),
    },
    Fix {
        id: "disk-check", icon: "disk",
        es: ["Buscar errores en el disco", "Revisa el disco de Windows y arregla lo que se pueda sin reiniciar.", "Archivos que desaparecen, juegos dañados o cargas eternas.", "Tarda unos minutos."],
        en: ["Check the disk for errors", "Checks the Windows disk and fixes what it can without restarting.", "Missing files, corrupted games or endless loading.", "Takes a few minutes."],
        action: Window("chkdsk.exe %SystemDrive% /scan"),
    },
    Fix {
        id: "disk-optimize", icon: "speed",
        es: ["Optimizar el disco", "Windows elige lo correcto: ordena un disco duro o avisa a un SSD de qué espacio está libre.", "El PC tarda mucho en abrir juegos.", "En un disco duro puede tardar una hora. En un SSD, segundos."],
        en: ["Optimize the disk", "Windows picks what is right: it tidies a hard drive or tells an SSD which space is free.", "The PC takes long to open games.", "Up to an hour on a hard drive. Seconds on an SSD."],
        action: Window("defrag.exe %SystemDrive% /O /U"),
    },
    Fix {
        id: "shader-cache", icon: "gpu",
        es: ["Vaciar la caché de la gráfica", "Borra los sombreadores guardados por DirectX, NVIDIA y AMD. Cada juego los vuelve a crear.", "Tirones o texturas rotas después de actualizar el driver.", "La primera partida de cada juego puede ir a tirones un rato."],
        en: ["Empty the graphics cache", "Deletes the shaders saved by DirectX, NVIDIA and AMD. Each game creates them again.", "Stutter or broken textures after a driver update.", "The first match of each game may stutter for a while."],
        action: Quiet("foreach ($p in 'D3DSCache','NVIDIA\\DXCache','NVIDIA\\GLCache','AMD\\DxCache','AMD\\DxcCache','AMD\\GLCache','AMD\\VkCache') { $d = Join-Path $env:LOCALAPPDATA $p; if (Test-Path -LiteralPath $d) { Get-ChildItem -LiteralPath $d -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue } }"),
    },
    Fix {
        id: "windows-update", icon: "download",
        es: ["Arreglar Windows Update", "Vacía lo descargado a medias y reinicia el servicio de actualizaciones.", "Las actualizaciones fallan o se quedan en el mismo porcentaje.", "La próxima búsqueda de actualizaciones tardará algo más."],
        en: ["Fix Windows Update", "Clears half-finished downloads and restarts the update service.", "Updates fail or stay stuck at the same percentage.", "The next update check will take a bit longer."],
        action: Quiet("Stop-Service wuauserv,bits -Force -ErrorAction SilentlyContinue; Remove-Item -Path (Join-Path $env:SystemRoot 'SoftwareDistribution\\Download\\*') -Recurse -Force -ErrorAction SilentlyContinue; Start-Service bits,wuauserv -ErrorAction SilentlyContinue"),
    },
    Fix {
        id: "audio", icon: "speaker",
        es: ["Recuperar el sonido", "Reinicia el servicio de sonido de Windows.", "Te quedas sin sonido o el micrófono deja de ir.", "El sonido se corta un par de segundos. Cierra antes el juego."],
        en: ["Bring the sound back", "Restarts the Windows sound service.", "You lose sound or the microphone stops working.", "Sound cuts out for a couple of seconds. Close the game first."],
        action: Quiet("Restart-Service AudioEndpointBuilder -Force; Start-Service Audiosrv"),
    },
    Fix {
        id: "bluetooth", icon: "wifi",
        es: ["Reiniciar el Bluetooth", "Apaga y enciende el servicio de Bluetooth.", "El mando o los cascos no conectan.", "Los aparatos Bluetooth se desconectan un momento."],
        en: ["Restart Bluetooth", "Turns the Bluetooth service off and on.", "Your controller or headset will not connect.", "Bluetooth devices disconnect for a moment."],
        action: Quiet("Restart-Service bthserv -Force"),
    },
    Fix {
        id: "explorer", icon: "desktop",
        es: ["Reiniciar el escritorio", "Cierra y vuelve a abrir la barra de tareas y el explorador.", "La barra de tareas o el menú Inicio no responden.", "La pantalla parpadea y se cierran las carpetas abiertas."],
        en: ["Restart the desktop", "Closes and reopens the taskbar and File Explorer.", "The taskbar or Start menu does not respond.", "The screen flickers and open folders close."],
        action: Quiet("Stop-Process -Name explorer -Force"),
    },
    Fix {
        id: "icons", icon: "refresh",
        es: ["Arreglar iconos", "Windows vuelve a dibujar todos los iconos.", "Iconos en blanco o cambiados.", "Unos segundos."],
        en: ["Fix icons", "Windows draws every icon again.", "Blank or wrong icons.", "A few seconds."],
        action: Quiet("& (Join-Path $env:SystemRoot 'System32\\ie4uinit.exe') -ClearIconCache; & (Join-Path $env:SystemRoot 'System32\\ie4uinit.exe') -show"),
    },
    Fix {
        id: "store", icon: "bag",
        es: ["Arreglar la Microsoft Store", "Vacía la caché de la Tienda.", "La Tienda o Xbox no abren o no descargan.", "Se abre una ventana negra y después la Tienda. No borra tus juegos."],
        en: ["Fix the Microsoft Store", "Empties the Store cache.", "The Store or Xbox will not open or download.", "A black window opens and then the Store. Your games are not deleted."],
        action: Tool("wsreset.exe"),
    },
    Fix {
        id: "gaming-services", icon: "gamepad",
        es: ["Arreglar los juegos de Xbox", "Reinicia los servicios de juego de Microsoft.", "Un juego de Game Pass no arranca o pide iniciar sesión todo el rato.", "Cierra antes los juegos de Xbox."],
        en: ["Fix Xbox games", "Restarts Microsoft's gaming services.", "A Game Pass game will not start or keeps asking you to sign in.", "Close Xbox games first."],
        action: Quiet("$s = @(Get-Service GamingServices,GamingServicesNet,XblAuthManager -ErrorAction SilentlyContinue); if (-not $s) { throw 'not-applicable' }; $s | Restart-Service -Force -ErrorAction SilentlyContinue"),
    },
    Fix {
        id: "clock", icon: "clock",
        es: ["Poner el reloj en hora", "Sincroniza la hora con internet.", "Los juegos en línea dicen que no hay conexión o que el certificado no vale.", "Unos segundos."],
        en: ["Set the clock", "Syncs the time with the internet.", "Online games say there is no connection or that a certificate is not valid.", "A few seconds."],
        action: Quiet("Set-Service w32time -StartupType Manual; Start-Service w32time; & (Join-Path $env:SystemRoot 'System32\\w32tm.exe') /resync /force | Out-Null; if ($LASTEXITCODE) { throw 'clock' }"),
    },
    Fix {
        id: "printer", icon: "printer",
        es: ["Vaciar la cola de impresión", "Borra los documentos atascados y reinicia la impresión.", "La impresora no imprime y no deja cancelar.", "Pierdes los documentos que estuvieran esperando."],
        en: ["Clear the print queue", "Deletes stuck documents and restarts printing.", "The printer does nothing and will not cancel.", "You lose the documents that were waiting."],
        action: Quiet("Stop-Service Spooler -Force; Remove-Item -Path (Join-Path $env:SystemRoot 'System32\\spool\\PRINTERS\\*') -Force -ErrorAction SilentlyContinue; Start-Service Spooler"),
    },
    Fix {
        id: "ram-test", icon: "memory",
        es: ["Comprobar la memoria RAM", "Abre la prueba de memoria de Windows.", "Pantallazos azules o juegos que se cierran solos, sobre todo tras activar XMP.", "Pide reiniciar y tarda unos 20 minutos."],
        en: ["Test the RAM", "Opens the Windows memory test.", "Blue screens or games closing by themselves, especially after turning XMP on.", "It asks to restart and takes about 20 minutes."],
        action: Tool("mdsched.exe"),
    },
];

pub fn list() -> Value {
    json!(FIXES
        .iter()
        .map(|f| json!({ "id": f.id, "icon": f.icon, "es": f.es, "en": f.en, "window": !matches!(f.action, Quiet(_)) }))
        .collect::<Vec<_>>())
}

/// The confirmation text, or an error for an unknown repair.
pub fn question(id: &str) -> Res<(String, String)> {
    let f = FIXES.iter().find(|f| f.id == id).ok_or("unknown-fix")?;
    Ok((format!("{}\n\n{}\n{}", f.es[0], f.es[1], f.es[3]), format!("{}\n\n{}\n{}", f.en[0], f.en[1], f.en[3])))
}

/// "done" or "opened" (it goes on in its own window).
pub fn run(id: &str, english: bool) -> Res<&'static str> {
    let f = FIXES.iter().find(|f| f.id == id).ok_or("unknown-fix")?;
    let system = sys::system32();
    match f.action {
        Quiet(script) => sys::ps(&format!("{script}; ConvertTo-Json $true"), 120).map(|_| "done"),
        Window(command) => {
            let end = if english { "Done. You can close this window." } else { "Terminado. Puedes cerrar esta ventana." };
            let params = format!("/d /c \"title Bear Performance & {command} & echo. & echo {end} & pause > nul\"");
            native::open_with(&system.join("cmd.exe").to_string_lossy(), &params).then_some("opened").ok_or_else(|| "open-failed".into())
        }
        Tool(exe) => native::open_with(&system.join(exe).to_string_lossy(), "").then_some("opened").ok_or_else(|| "open-failed".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_fix_explains_itself_and_uses_tools_that_exist() {
        let mut ids: Vec<&str> = FIXES.iter().map(|f| f.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), FIXES.len());
        for f in FIXES {
            assert!(f.es.iter().chain(f.en.iter()).all(|t| t.len() > 3), "{}", f.id);
            let exes: Vec<&str> = match f.action {
                Window(c) => c.split(" & ").map(|c| c.split(' ').next().unwrap()).collect(),
                Tool(e) => vec![e],
                Quiet(_) => vec![],
            };
            for exe in exes {
                assert!(sys::system32().join(exe).is_file(), "{exe}");
            }
        }
        assert!(run("nada", false).is_err() && question("nada").is_err());
    }
}
