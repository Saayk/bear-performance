//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! Apps that come with Windows and many people never open. Only the ones in this list can be removed,
//! only for the current user, and Windows keeps a way to bring each one back.

use crate::sys::{self, Res};
use serde_json::{json, Value};

type Row = (&'static str, &'static str, &'static str, &'static str, &'static str);
/// Package name, name shown (es, en), what it is (es, en).
const APPS: &[Row] = &[
    ("Microsoft.BingNews", "Noticias", "News", "Noticias de Microsoft Start.", "News from Microsoft Start."),
    ("Microsoft.BingWeather", "El tiempo", "Weather", "La previsión del tiempo.", "The weather forecast."),
    ("Microsoft.BingSearch", "Búsqueda de Bing", "Bing Search", "Resultados de internet dentro del buscador de Inicio.", "Internet results inside Start search."),
    ("Microsoft.Copilot", "Copilot", "Copilot", "El asistente de inteligencia artificial de Microsoft.", "Microsoft's AI assistant."),
    ("Microsoft.GetHelp", "Obtener ayuda", "Get Help", "El chat de soporte de Microsoft.", "Microsoft's support chat."),
    ("Microsoft.Getstarted", "Consejos", "Tips", "Trucos para aprender Windows.", "Tips to learn Windows."),
    ("Microsoft.MicrosoftOfficeHub", "Office / Microsoft 365", "Office / Microsoft 365", "Un acceso a la web de Office. Word y Excel no se tocan.", "A shortcut to the Office website. Word and Excel are not touched."),
    ("Microsoft.MicrosoftSolitaireCollection", "Solitario", "Solitaire", "Juegos de cartas con anuncios.", "Card games with ads."),
    ("Microsoft.MixedReality.Portal", "Realidad mixta", "Mixed Reality", "Para cascos de Windows Mixed Reality, ya abandonados.", "For Windows Mixed Reality headsets, now discontinued."),
    ("Microsoft.OutlookForWindows", "Outlook (nuevo)", "Outlook (new)", "El correo de Microsoft. No la quites si lees ahí tu correo.", "Microsoft's mail app. Keep it if you read your mail there."),
    ("Microsoft.People", "Contactos", "People", "Una agenda de contactos.", "A contacts book."),
    ("Microsoft.PowerAutomateDesktop", "Power Automate", "Power Automate", "Automatización de tareas de oficina.", "Office task automation."),
    ("Microsoft.SkypeApp", "Skype", "Skype", "Skype cerró en 2025.", "Skype shut down in 2025."),
    ("Microsoft.Todos", "Microsoft To Do", "Microsoft To Do", "Listas de tareas.", "To-do lists."),
    ("Microsoft.Windows.DevHome", "Dev Home", "Dev Home", "Panel para programadores.", "A panel for developers."),
    ("Microsoft.WindowsFeedbackHub", "Centro de opiniones", "Feedback Hub", "Para enviar quejas a Microsoft.", "For sending complaints to Microsoft."),
    ("Microsoft.WindowsMaps", "Mapas", "Maps", "Los mapas de Windows, ya sin soporte.", "Windows Maps, no longer supported."),
    ("Microsoft.YourPhone", "Enlace Móvil", "Phone Link", "Ver tu móvil en el PC. No la quites si la usas.", "See your phone on the PC. Keep it if you use it."),
    ("Microsoft.ZuneVideo", "Películas y TV", "Movies & TV", "El reproductor de vídeo antiguo.", "The old video player."),
    ("Microsoft.549981C3F5F10", "Cortana", "Cortana", "El antiguo asistente de voz, ya apagado por Microsoft.", "The old voice assistant, already switched off by Microsoft."),
    ("MicrosoftCorporationII.QuickAssist", "Asistencia rápida", "Quick Assist", "Dejar que otra persona controle tu PC a distancia.", "Lets another person control your PC remotely."),
    ("MSTeams", "Microsoft Teams", "Microsoft Teams", "Videollamadas. No la quites si la usas para clase o trabajo.", "Video calls. Keep it if you use it for school or work."),
    ("MicrosoftTeams", "Chat (Teams personal)", "Chat (personal Teams)", "El chat de la barra de tareas.", "The taskbar chat."),
    ("Clipchamp.Clipchamp", "Clipchamp", "Clipchamp", "Un editor de vídeo.", "A video editor."),
    ("7EE7776C.LinkedInforWindows", "LinkedIn", "LinkedIn", "La red social de trabajo.", "The work social network."),
    ("king.com.CandyCrushSaga", "Candy Crush Saga", "Candy Crush Saga", "Un juego instalado como anuncio.", "A game installed as an ad."),
    ("king.com.CandyCrushSodaSaga", "Candy Crush Soda", "Candy Crush Soda", "Un juego instalado como anuncio.", "A game installed as an ad."),
];

fn known(id: &str) -> Res<&'static Row> {
    APPS.iter().find(|a| a.0 == id).ok_or_else(|| "unknown-app".into())
}

fn row(a: &Row) -> Value {
    json!({ "id": a.0, "name": [a.1, a.2], "what": [a.3, a.4] })
}

/// Listed apps this user has, plus the ones removed from here that can come back.
pub fn list(removed: &[String]) -> Res<Value> {
    let names: Vec<String> = APPS.iter().map(|a| sys::quote(a.0)).collect();
    let v = sys::ps(
        &format!("$n = @({}); ConvertTo-Json -Compress -InputObject @(Get-AppxPackage | Where-Object {{ $n -contains $_.Name -and -not $_.NonRemovable }} | ForEach-Object {{ $_.Name }})", names.join(",")),
        60,
    )?;
    let here: Vec<&str> = v.as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    Ok(json!({
        "installed": APPS.iter().filter(|a| here.contains(&a.0)).map(row).collect::<Vec<_>>(),
        "removed": APPS.iter().filter(|a| removed.iter().any(|r| r == a.0) && !here.contains(&a.0)).map(row).collect::<Vec<_>>(),
    }))
}

pub fn remove(id: &str) -> Res<()> {
    let id = known(id)?.0;
    sys::ps(&format!("Get-AppxPackage -Name {0} | Remove-AppxPackage; if (Get-AppxPackage -Name {0}) {{ throw 'still-there' }}; ConvertTo-Json $true", sys::quote(id)), 120).map(|_| ())
}

/// Registers the copy Windows still has on disk. False: it is not there and the Store has to bring it.
pub fn bring_back(id: &str) -> Res<bool> {
    let id = known(id)?.0;
    let v = sys::ps(
        &format!(
            "$p = Get-AppxPackage -AllUsers -Name {0} | Where-Object {{ $_.InstallLocation -and (Test-Path -LiteralPath (Join-Path $_.InstallLocation 'AppxManifest.xml')) }} | Select-Object -First 1; \
             if ($p) {{ try {{ Add-AppxPackage -DisableDevelopmentMode -Register (Join-Path $p.InstallLocation 'AppxManifest.xml') }} catch {{}} }}; ConvertTo-Json ([bool](Get-AppxPackage -Name {0}))",
            sys::quote(id)
        ),
        120,
    )?;
    Ok(v == true)
}

/// The Store search for an app Windows no longer has on disk.
pub fn store_link(id: &str) -> Res<String> {
    let name = known(id)?.2;
    Ok(format!("ms-windows-store://search/?query={}", name.split('(').next().unwrap_or(name).trim().replace(' ', "%20").replace('&', "%26").replace('/', "%2F")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_listed_apps() {
        for bad in ["Microsoft.WindowsStore", "*", "Microsoft.XboxGamingOverlay", ""] {
            assert!(remove(bad).is_err(), "{bad}");
        }
        assert!(APPS.iter().all(|a| !a.0.contains(['*', '?', '\''])));
        assert_eq!(store_link("Microsoft.ZuneVideo").unwrap(), "ms-windows-store://search/?query=Movies%20%26%20TV");
    }

    /// Read-only.
    #[test]
    fn listing_works_here() {
        let v = list(&["Microsoft.SkypeApp".into()]).unwrap();
        assert!(v["installed"].is_array() && v["removed"].is_array());
    }
}
