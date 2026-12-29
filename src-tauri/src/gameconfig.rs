//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! The game's own graphics settings. Every value is found inside the file the game already wrote and
//! only that value is replaced, so key binds, sensitivity and anything we do not know stay untouched.
//! A key the game does not have is never added: that way a new version of the game cannot be broken.
//! Quality is only ever lowered. The engine keeps the old values (undo) and a copy of the whole file.

use crate::sys::{reg, Res};
use serde_json::{json, Value};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// What a level does to one setting. Nothing here can raise the quality of a game.
#[derive(Clone, Copy, Debug)]
pub enum Rule {
    /// Always this value.
    Set(&'static str),
    /// A number that may only go down.
    AtMost(f64),
    /// Like AtMost, but 0 means "automatic" and is replaced too.
    AtMostOrAuto(f64),
    /// A number that may only go up (a scale where more means lighter).
    AtLeast(f64),
    /// Words from the heaviest to the lightest: moves only towards the light end, up to the index.
    Down(&'static [&'static str], usize),
    /// An FPS limit: 0 is no limit in this game, so any limit is removed.
    NoLimit,
    Keep,
}
use Rule::*;

const BOOL: &[&str] = &["true", "false"];

/// One setting: section (ini only), key, names, why it matters, and what each level does.
pub struct Item {
    pub section: &'static str,
    pub key: &'static str,
    pub es: &'static str,
    pub en: &'static str,
    pub why: (&'static str, &'static str),
    pub levels: [Rule; 3],
}

const fn it(section: &'static str, key: &'static str, es: &'static str, en: &'static str, why: (&'static str, &'static str), levels: [Rule; 3]) -> Item {
    Item { section, key, es, en, why, levels }
}

pub const LEVELS: [&str; 3] = ["equilibrado", "rendimiento", "galactico"];

pub fn level_index(level: &str) -> Option<usize> {
    LEVELS.iter().position(|l| *l == level)
}

// ------------------------------------------------------------------ why each kind of setting matters

const DISTANCE: (&str, &str) = (
    "Cuánto mundo se dibuja a lo lejos. Es de lo que más pesa en el procesador.",
    "How much of the world is drawn far away. One of the heaviest settings for the processor.",
);
const SHADOWS: (&str, &str) = ("Las sombras son de lo que más FPS cuesta en casi todos los juegos.", "Shadows are among the most expensive settings in almost every game.");
const LIGHTS: (&str, &str) = ("Luces y rebotes calculados en cada imagen. Muy caros para la gráfica.", "Lighting and bounces computed every frame. Very expensive for the graphics card.");
const REFLECTIONS: (&str, &str) = ("Reflejos en agua, cristal y metal. Bonitos, pero caros.", "Reflections on water, glass and metal. Pretty, but expensive.");
const EFFECTS: (&str, &str) = ("Humo, chispas y explosiones. Bajarlo evita tirones cuando pasan muchas cosas a la vez.", "Smoke, sparks and explosions. Lowering it avoids stutter when a lot happens at once.");
const POST: (&str, &str) = ("Filtros de pantalla: brillo, desenfoque, profundidad. Quitan FPS y ensucian la imagen.", "Screen filters: bloom, blur, depth of field. They cost FPS and muddy the picture.");
const TEXTURES: (&str, &str) = ("Detalle de las superficies. Si la gráfica se queda sin memoria, hay tirones.", "Surface detail. If the graphics card runs out of memory, the game stutters.");
const EDGES: (&str, &str) = ("Suaviza los bordes dentados. A menos nivel, más FPS y bordes más marcados.", "Smooths jagged edges. A lower level gives more FPS and sharper steps.");
const GRASS: (&str, &str) = ("Hierba y plantas. Menos plantas son más FPS y se ve mejor a los rivales.", "Grass and plants. Fewer of them means more FPS and rivals are easier to see.");
const RESOLUTION: (&str, &str) = (
    "El juego se dibuja por dentro a menos resolución y se amplía. Es lo que más FPS da si te limita la gráfica; se ve algo más borroso.",
    "The game is drawn internally at a lower resolution and scaled up. The biggest FPS gain when the graphics card is the limit; it looks a bit softer.",
);
const VSYNC: (&str, &str) = ("Espera a la pantalla antes de mostrar cada imagen: limita los FPS y añade retardo.", "Waits for the screen before showing each frame: it caps the FPS and adds delay.");
const LIMIT: (&str, &str) = ("Quita el tope de FPS del juego para que use todo lo que da tu PC.", "Removes the game's FPS cap so it can use everything your PC can give.");
const PEOPLE: (&str, &str) = ("Gente y coches en la calle. Los mueve el procesador.", "People and cars on the street. The processor moves them.");
const DETAIL: (&str, &str) = ("Materiales y formas más sencillos: menos trabajo para la gráfica.", "Simpler materials and shapes: less work for the graphics card.");

const MINECRAFT: &[Item] = &[
    it("", "renderDistance", "Distancia de visión", "Render distance", DISTANCE, [AtMost(12.0), AtMost(8.0), AtMost(6.0)]),
    it("", "simulationDistance", "Distancia de simulación", "Simulation distance", ("Hasta dónde se mueven animales, cultivos y máquinas en tus mundos. Pesa mucho en el procesador.", "How far away animals, crops and machines keep moving in your worlds. Heavy on the processor."), [AtMost(8.0), AtMost(6.0), AtMost(5.0)]),
    it("", "graphicsMode", "Gráficos", "Graphics", DETAIL, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it("", "graphicsPreset", "Preajuste de gráficos", "Graphics preset", ("Pasa a «personalizado» para que Minecraft respete los valores de aquí.", "Set to \"custom\" so Minecraft respects the values here."), [Set("custom"), Set("custom"), Set("custom")]),
    it("", "ao", "Luz suave", "Smooth lighting", LIGHTS, [Keep, Keep, Down(BOOL, 1)]),
    it("", "entityShadows", "Sombras de criaturas", "Entity shadows", SHADOWS, [Keep, Down(BOOL, 1), Down(BOOL, 1)]),
    it("", "renderClouds", "Nubes", "Clouds", ("Las nubes en 3D cuestan FPS y no cambian la partida.", "3D clouds cost FPS and change nothing in the game."), [Down(&["true", "fast", "false"], 1), Down(&["true", "fast", "false"], 2), Down(&["true", "fast", "false"], 2)]),
    it("", "particles", "Partículas", "Particles", EFFECTS, [AtLeast(1.0), AtLeast(1.0), AtLeast(2.0)]),
    it("", "biomeBlendRadius", "Mezcla de biomas", "Biome blend", ("Difumina el color entre biomas. Cuesta procesador al cargar terreno.", "Blends colours between biomes. Costs processor time while terrain loads."), [AtMost(2.0), AtMost(1.0), AtMost(0.0)]),
    it("", "entityDistanceScaling", "Distancia de criaturas", "Entity distance", DISTANCE, [AtMost(1.0), AtMost(0.75), AtMost(0.5)]),
    it("", "cutoutLeaves", "Hojas transparentes", "See-through leaves", GRASS, [Keep, Down(BOOL, 1), Down(BOOL, 1)]),
    it("", "improvedTransparency", "Transparencia mejorada", "Improved transparency", LIGHTS, [Down(BOOL, 1), Down(BOOL, 1), Down(BOOL, 1)]),
    it("", "textureFiltering", "Filtrado de texturas", "Texture filtering", TEXTURES, [Keep, AtMost(0.0), AtMost(0.0)]),
    it("", "weatherRadius", "Lluvia y nieve", "Rain and snow", EFFECTS, [Keep, AtMost(5.0), AtMost(3.0)]),
    it("", "enableVsync", "Sincronización vertical", "VSync", VSYNC, [Down(BOOL, 1), Down(BOOL, 1), Down(BOOL, 1)]),
    it("", "maxFps", "Límite de FPS", "FPS limit", LIMIT, [Keep, AtLeast(260.0), AtLeast(260.0)]),
];

const SG: &str = "ScalabilityGroups";
const ANY: &str = "*";
const UNREAL: &[Item] = &[
    it(SG, "sg.ResolutionQuality", "Resolución interna (%)", "Internal resolution (%)", RESOLUTION, [Keep, AtMost(83.0), AtMost(67.0)]),
    it(SG, "sg.ViewDistanceQuality", "Distancia de visión", "View distance", DISTANCE, [AtMost(2.0), AtMost(1.0), AtMost(0.0)]),
    it(SG, "sg.AntiAliasingQuality", "Suavizado de bordes", "Anti-aliasing", EDGES, [AtMost(2.0), AtMost(1.0), AtMost(0.0)]),
    it(SG, "sg.ShadowQuality", "Sombras", "Shadows", SHADOWS, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it(SG, "sg.GlobalIlluminationQuality", "Iluminación global", "Global illumination", LIGHTS, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it(SG, "sg.ReflectionQuality", "Reflejos", "Reflections", REFLECTIONS, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it(SG, "sg.PostProcessQuality", "Filtros de pantalla", "Post processing", POST, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it(SG, "sg.TextureQuality", "Texturas", "Textures", TEXTURES, [AtMost(2.0), AtMost(2.0), AtMost(1.0)]),
    it(SG, "sg.EffectsQuality", "Efectos", "Effects", EFFECTS, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it(SG, "sg.FoliageQuality", "Vegetación", "Foliage", GRASS, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it(SG, "sg.ShadingQuality", "Materiales", "Shading", DETAIL, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it(SG, "sg.LandscapeQuality", "Terreno", "Landscape", DETAIL, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it(ANY, "bUseVSync", "Sincronización vertical", "VSync", VSYNC, [Down(BOOL, 1), Down(BOOL, 1), Down(BOOL, 1)]),
    it(ANY, "bMotionBlur", "Desenfoque de movimiento", "Motion blur", POST, [Down(BOOL, 1), Down(BOOL, 1), Down(BOOL, 1)]),
    it(ANY, "bShowGrass", "Hierba", "Grass", GRASS, [Keep, Down(BOOL, 1), Down(BOOL, 1)]),
    it(ANY, "bRayTracing", "Trazado de rayos", "Ray tracing", LIGHTS, [Down(BOOL, 1), Down(BOOL, 1), Down(BOOL, 1)]),
    it(ANY, "bUseNanite", "Geometría Nanite", "Nanite geometry", DETAIL, [Keep, Down(BOOL, 1), Down(BOOL, 1)]),
    it(ANY, "FrameRateLimit", "Límite de FPS", "FPS limit", LIMIT, [Keep, NoLimit, NoLimit]),
    it("D3DRHIPreference", "PreferredFeatureLevel", "Modo de dibujado", "Rendering mode", ("Cambia al «Modo Rendimiento» del propio juego: gráficos simples y muchos más FPS.", "Switches to the game's own \"Performance Mode\": simple graphics and far more FPS."), [Keep, Down(&["sm6", "sm5", "es31"], 2), Down(&["sm6", "sm5", "es31"], 2)]),
];

const ROCKET: &str = "SystemSettings";
const ROCKET_LEAGUE: &[Item] = &[
    it(ROCKET, "DynamicShadows", "Sombras", "Shadows", SHADOWS, [Keep, Down(BOOL, 1), Down(BOOL, 1)]),
    it(ROCKET, "LightEnvironmentShadows", "Sombras de ambiente", "Ambient shadows", SHADOWS, [Down(BOOL, 1), Down(BOOL, 1), Down(BOOL, 1)]),
    it(ROCKET, "DynamicLights", "Luces dinámicas", "Dynamic lights", LIGHTS, [Keep, Keep, Down(BOOL, 1)]),
    it(ROCKET, "AmbientOcclusion", "Sombreado ambiental", "Ambient occlusion", SHADOWS, [Down(BOOL, 1), Down(BOOL, 1), Down(BOOL, 1)]),
    it(ROCKET, "Bloom", "Resplandor", "Bloom", POST, [Keep, Down(BOOL, 1), Down(BOOL, 1)]),
    it(ROCKET, "bAllowLightShafts", "Rayos de luz", "Light shafts", LIGHTS, [Down(BOOL, 1), Down(BOOL, 1), Down(BOOL, 1)]),
    it(ROCKET, "LensFlares", "Destellos", "Lens flares", POST, [Down(BOOL, 1), Down(BOOL, 1), Down(BOOL, 1)]),
    it(ROCKET, "DepthOfField", "Profundidad de campo", "Depth of field", POST, [Down(BOOL, 1), Down(BOOL, 1), Down(BOOL, 1)]),
    it(ROCKET, "MotionBlur", "Desenfoque de movimiento", "Motion blur", POST, [Down(BOOL, 1), Down(BOOL, 1), Down(BOOL, 1)]),
    it(ROCKET, "Distortion", "Distorsión", "Distortion", POST, [Keep, Down(BOOL, 1), Down(BOOL, 1)]),
    it(ROCKET, "UseVsync", "Sincronización vertical", "VSync", VSYNC, [Down(BOOL, 1), Down(BOOL, 1), Down(BOOL, 1)]),
];

const CS2: &[Item] = &[
    it("", "setting.msaa_samples", "Suavizado de bordes", "Anti-aliasing", EDGES, [AtMost(4.0), AtMost(2.0), AtMost(0.0)]),
    it("", "setting.videocfg_shadow_quality", "Sombras", "Shadows", SHADOWS, [AtMost(2.0), AtMost(1.0), AtMost(0.0)]),
    it("", "setting.videocfg_texture_detail", "Texturas y modelos", "Textures and models", TEXTURES, [AtMost(2.0), AtMost(1.0), AtMost(0.0)]),
    it("", "setting.shaderquality", "Sombreadores", "Shaders", DETAIL, [AtMost(0.0), AtMost(0.0), AtMost(0.0)]),
    it("", "setting.videocfg_particle_detail", "Partículas", "Particles", EFFECTS, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it("", "setting.videocfg_ao_detail", "Sombreado ambiental", "Ambient occlusion", SHADOWS, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it("", "setting.videocfg_fsr_detail", "Escalado FSR", "FSR upscaling", RESOLUTION, [Keep, AtLeast(2.0), AtLeast(3.0)]),
    it("", "setting.mat_vsync", "Sincronización vertical", "VSync", VSYNC, [AtMost(0.0), AtMost(0.0), AtMost(0.0)]),
    it("", "setting.r_low_latency", "NVIDIA Reflex", "NVIDIA Reflex", ("Reduce el tiempo entre tu clic y la pantalla en gráficas NVIDIA.", "Shortens the time from your click to the screen on NVIDIA cards."), [AtLeast(1.0), AtLeast(1.0), AtLeast(1.0)]),
];

const APEX: &[Item] = &[
    it("", "setting.csm_enabled", "Sombras del sol", "Sun shadows", SHADOWS, [Keep, Keep, AtMost(0.0)]),
    it("", "setting.csm_coverage", "Alcance de sombras", "Shadow coverage", SHADOWS, [AtMost(1.0), AtMost(1.0), AtMost(0.0)]),
    it("", "setting.shadow_enable", "Sombras de luces", "Light shadows", SHADOWS, [Keep, AtMost(0.0), AtMost(0.0)]),
    it("", "setting.volumetric_lighting", "Luz volumétrica", "Volumetric lighting", LIGHTS, [AtMost(0.0), AtMost(0.0), AtMost(0.0)]),
    it("", "setting.volumetric_fog", "Niebla volumétrica", "Volumetric fog", LIGHTS, [AtMost(0.0), AtMost(0.0), AtMost(0.0)]),
    it("", "setting.particle_cpu_level", "Partículas", "Particles", EFFECTS, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it("", "setting.cl_ragdoll_maxcount", "Cuerpos en el suelo", "Bodies on the ground", EFFECTS, [AtMost(4.0), AtMost(0.0), AtMost(0.0)]),
    it("", "setting.mat_forceaniso", "Filtrado de texturas", "Texture filtering", TEXTURES, [AtMost(8.0), AtMost(2.0), AtMost(1.0)]),
    it("", "setting.mat_vsync_mode", "Sincronización vertical", "VSync", VSYNC, [AtMost(0.0), AtMost(0.0), AtMost(0.0)]),
];

const GTA5: &[Item] = &[
    it("", "Tessellation", "Teselación", "Tessellation", DETAIL, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it("", "LodScale", "Distancia de detalle", "Distance scaling", DISTANCE, [AtMost(1.0), AtMost(0.5), AtMost(0.0)]),
    it("", "MaxLodScale", "Distancia ampliada", "Extended distance", DISTANCE, [AtMost(0.0), AtMost(0.0), AtMost(0.0)]),
    it("", "ShadowQuality", "Sombras", "Shadows", SHADOWS, [AtMost(2.0), AtMost(1.0), AtMost(0.0)]),
    it("", "Shadow_SoftShadows", "Sombras suaves", "Soft shadows", SHADOWS, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it("", "UltraShadows_Enabled", "Sombras ultra", "Ultra shadows", SHADOWS, [Down(BOOL, 1), Down(BOOL, 1), Down(BOOL, 1)]),
    it("", "Shadow_LongShadows", "Sombras largas", "Long shadows", SHADOWS, [Down(BOOL, 1), Down(BOOL, 1), Down(BOOL, 1)]),
    it("", "SSAO", "Sombreado ambiental", "Ambient occlusion", SHADOWS, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it("", "ReflectionQuality", "Reflejos", "Reflections", REFLECTIONS, [AtMost(2.0), AtMost(1.0), AtMost(0.0)]),
    it("", "ReflectionMSAA", "Suavizado de reflejos", "Reflection smoothing", REFLECTIONS, [AtMost(0.0), AtMost(0.0), AtMost(0.0)]),
    it("", "MSAA", "Suavizado MSAA", "MSAA", EDGES, [AtMost(0.0), AtMost(0.0), AtMost(0.0)]),
    it("", "AnisotropicFiltering", "Filtrado de texturas", "Texture filtering", TEXTURES, [AtMost(8.0), AtMost(4.0), AtMost(0.0)]),
    it("", "TextureQuality", "Texturas", "Textures", TEXTURES, [AtMost(2.0), AtMost(1.0), AtMost(0.0)]),
    it("", "ParticleQuality", "Partículas", "Particles", EFFECTS, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it("", "WaterQuality", "Agua", "Water", REFLECTIONS, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it("", "GrassQuality", "Hierba", "Grass", GRASS, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it("", "ShaderQuality", "Sombreadores", "Shaders", DETAIL, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it("", "PostFX", "Filtros de pantalla", "Post effects", POST, [AtMost(1.0), AtMost(0.0), AtMost(0.0)]),
    it("", "DoF", "Profundidad de campo", "Depth of field", POST, [Down(BOOL, 1), Down(BOOL, 1), Down(BOOL, 1)]),
    it("", "MotionBlurStrength", "Desenfoque de movimiento", "Motion blur", POST, [AtMost(0.0), AtMost(0.0), AtMost(0.0)]),
    it("", "CityDensity", "Gente y tráfico", "People and traffic", PEOPLE, [Keep, AtMost(0.5), AtMost(0.1)]),
    it("", "PedVarietyMultiplier", "Variedad de gente", "People variety", PEOPLE, [Keep, AtMost(0.5), AtMost(0.2)]),
    it("", "VehicleVarietyMultiplier", "Variedad de coches", "Vehicle variety", PEOPLE, [Keep, AtMost(0.5), AtMost(0.2)]),
    it("", "VSync", "Sincronización vertical", "VSync", VSYNC, [AtMost(0.0), AtMost(0.0), AtMost(0.0)]),
];

const ROBLOX: &[Item] = &[
    it("", "SavedQualityLevel", "Calidad gráfica (de 1 a 10)", "Graphics quality (1 to 10)", DETAIL, [AtMostOrAuto(6.0), AtMostOrAuto(3.0), AtMostOrAuto(1.0)]),
    it("", "FramerateCap", "Límite de FPS", "FPS limit", ("Roblox viene limitado a 60 FPS. Lo sube a 240, el máximo que admite.", "Roblox is capped at 60 FPS by default. Raises it to 240, the most it supports."), [AtLeast(240.0), AtLeast(240.0), AtLeast(240.0)]),
];

// ------------------------------------------------------------------ files

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Format {
    /// key:value
    Colon,
    /// [section] key=value
    Ini,
    /// "key"  "value"
    Vdf,
    /// <Key value="x" />
    XmlAttr,
    /// <type name="Key">x</type>
    XmlName,
}

impl Format {
    fn name(self) -> &'static str {
        match self {
            Format::Colon => "colon",
            Format::Ini => "ini",
            Format::Vdf => "vdf",
            Format::XmlAttr => "xmlattr",
            Format::XmlName => "xmlname",
        }
    }
    fn of(name: &str) -> Option<Format> {
        [Format::Colon, Format::Ini, Format::Vdf, Format::XmlAttr, Format::XmlName].into_iter().find(|f| f.name() == name)
    }
}

/// The file's text plus how to write it back byte for byte the same.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Encoding {
    Utf8,
    Utf8Bom,
    Utf16,
    /// Anything else: one byte is one character, so every byte we do not touch survives.
    Bytes,
}

fn decode(bytes: &[u8]) -> Res<(String, Encoding)> {
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        if rest.len() % 2 != 0 {
            return Err("config-encoding".into());
        }
        let units: Vec<u16> = rest.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        return String::from_utf16(&units).map(|t| (t, Encoding::Utf16)).map_err(|_| "config-encoding".into());
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        return Err("config-encoding".into());
    }
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return std::str::from_utf8(rest).map(|t| (t.to_string(), Encoding::Utf8Bom)).map_err(|_| "config-encoding".into());
    }
    Ok(match std::str::from_utf8(bytes) {
        Ok(t) => (t.to_string(), Encoding::Utf8),
        Err(_) => (bytes.iter().map(|b| *b as char).collect(), Encoding::Bytes),
    })
}

fn encode(text: &str, encoding: Encoding) -> Vec<u8> {
    match encoding {
        Encoding::Utf8 => text.as_bytes().to_vec(),
        Encoding::Utf8Bom => [&[0xEF, 0xBB, 0xBF], text.as_bytes()].concat(),
        Encoding::Utf16 => [0xFF, 0xFE].into_iter().chain(text.encode_utf16().flat_map(u16::to_le_bytes)).collect(),
        Encoding::Bytes => text.chars().map(|c| c as u32 as u8).collect(),
    }
}

/// Byte ranges of each line, without its line ending.
fn lines(text: &str) -> impl Iterator<Item = Range<usize>> + '_ {
    let mut at = 0;
    text.split_inclusive('\n').map(move |line| {
        let start = at;
        at += line.len();
        start..start + line.trim_end_matches(['\r', '\n']).len()
    })
}

/// Where the value of a key is written (without its quotes). None: the game does not have that setting.
fn locate(text: &str, format: Format, section: &str, key: &str) -> Option<Range<usize>> {
    match format {
        Format::Colon | Format::Ini => {
            let separator = if format == Format::Colon { ':' } else { '=' };
            let mut current = String::new();
            for r in lines(text) {
                let line = &text[r.clone()];
                let clean = line.trim();
                if format == Format::Ini && clean.starts_with('[') && clean.ends_with(']') {
                    current = clean[1..clean.len() - 1].to_string();
                    continue;
                }
                if format == Format::Ini && section != ANY && !current.eq_ignore_ascii_case(section) {
                    continue;
                }
                let Some(at) = line.find(separator) else { continue };
                if line[..at].trim() != key {
                    continue;
                }
                let raw = &line[at + 1..];
                let mut start = r.start + at + 1 + (raw.len() - raw.trim_start().len());
                let mut end = r.start + at + 1 + raw.trim_end().len();
                if end < start {
                    end = start;
                }
                if end - start >= 2 && text[start..end].starts_with('"') && text[start..end].ends_with('"') {
                    start += 1;
                    end -= 1;
                }
                return Some(start..end);
            }
            None
        }
        Format::Vdf => {
            let name = format!("\"{key}\"");
            for r in lines(text) {
                let line = &text[r.clone()];
                let Some(at) = line.find(&name) else { continue };
                if !line[..at].trim().is_empty() {
                    continue;
                }
                let after = at + name.len();
                let open = after + line[after..].find('"')? + 1;
                let close = open + line[open..].find('"')?;
                return Some(r.start + open..r.start + close);
            }
            None
        }
        Format::XmlAttr => {
            let mut from = 0;
            let name = format!("<{key}");
            while let Some(at) = text[from..].find(&name).map(|i| i + from) {
                let after = at + name.len();
                from = after;
                if !text[after..].starts_with(|c: char| c.is_whitespace()) {
                    continue;
                }
                let end = after + text[after..].find('>')?;
                let open = after + text[after..end].find("value=\"")? + 7;
                let close = open + text[open..end].find('"')?;
                return Some(open..close);
            }
            None
        }
        Format::XmlName => {
            let at = text.find(&format!("name=\"{key}\""))?;
            let open = at + text[at..].find('>')? + 1;
            let close = open + text[open..].find('<')?;
            Some(open..close)
        }
    }
}

fn same(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
        || match (a.parse::<f64>(), b.parse::<f64>()) {
            (Ok(x), Ok(y)) => (x - y).abs() < 1e-4,
            _ => false,
        }
}

/// Writes a number the way the game had it (as many decimals as before).
fn like(old: &str, value: f64) -> String {
    match old.split_once('.') {
        Some((_, decimals)) => format!("{value:.*}", decimals.len().clamp(1, 8)),
        None if value.fract() == 0.0 => format!("{value:.0}"),
        None => format!("{value}"),
    }
}

/// The word with the same capital letters style as before ("True" stays "False", not "false").
fn like_word(old: &str, word: &str) -> String {
    if old.chars().next().is_some_and(char::is_uppercase) {
        if old.len() > 1 && old.chars().all(|c| !c.is_lowercase()) {
            return word.to_uppercase();
        }
        let mut c = word.chars();
        return c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default();
    }
    word.to_string()
}

/// The new value of a setting, or None when it is already as light as the level asks.
fn wanted(rule: Rule, old: &str) -> Option<String> {
    let number = old.parse::<f64>().ok().filter(|n| n.is_finite());
    let new = match rule {
        Keep => return None,
        Set(v) => v.to_string(),
        AtMost(max) => {
            let n = number?;
            (n > max).then(|| like(old, max))?
        }
        AtMostOrAuto(max) => {
            let n = number?;
            (n > max || n == 0.0).then(|| like(old, max))?
        }
        AtLeast(min) => {
            let n = number?;
            (n < min).then(|| like(old, min))?
        }
        Down(words, to) => {
            let now = words.iter().position(|w| w.eq_ignore_ascii_case(old))?;
            (now < to).then(|| like_word(old, words[to]))?
        }
        NoLimit => {
            let n = number?;
            (n > 0.0).then(|| like(old, 0.0))?
        }
    };
    (!same(old, &new)).then_some(new)
}

// ------------------------------------------------------------------ games

pub struct Game {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
    pub format: Format,
    pub items: &'static [Item],
    /// Width and height keys, for games without an internal resolution setting.
    pub resolution: Option<(&'static str, &'static str)>,
    /// The game rewrites its file when it closes, so it must not be running.
    pub exes: Vec<String>,
}

fn env(name: &str) -> PathBuf {
    PathBuf::from(std::env::var(name).unwrap_or_default())
}

/// The real Documents folder (it is often inside OneDrive).
fn documents() -> PathBuf {
    let known = reg::get("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\User Shell Folders", "Personal").ok();
    let raw = known.and_then(|v| v["value"].as_str().map(String::from)).filter(|v| !v.is_empty());
    match raw {
        Some(p) => PathBuf::from(p.replace("%USERPROFILE%", &env("USERPROFILE").to_string_lossy())),
        None => env("USERPROFILE").join("Documents"),
    }
}

fn newest(paths: Vec<PathBuf>) -> Option<PathBuf> {
    paths.into_iter().filter(|p| p.is_file()).max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok())
}

/// The settings file of an Unreal game: the platform folder it used last.
fn unreal(folder: &Path) -> Option<PathBuf> {
    let config = folder.join("Saved\\Config");
    newest(["WindowsClient", "Windows", "WindowsNoEditor", "WinGDK", "WinGDKClient"].iter().map(|d| config.join(d).join("GameUserSettings.ini")).collect())
}

/// Unreal folder in %LOCALAPPDATA% -> id, name and executable.
const UNREAL_GAMES: &[(&str, &str, &str, &str)] = &[
    ("FortniteGame", "fortnite", "Fortnite", "FortniteClient-Win64-Shipping.exe"),
    ("Pal", "palworld", "Palworld", "Palworld-Win64-Shipping.exe"),
    ("Marvel", "marvel-rivals", "Marvel Rivals", "Marvel-Win64-Shipping.exe"),
    ("Discovery", "the-finals", "THE FINALS", "Discovery.exe"),
    ("DeadByDaylight", "dead-by-daylight", "Dead by Daylight", "DeadByDaylight-Win64-Shipping.exe"),
    ("TslGame", "pubg", "PUBG: BATTLEGROUNDS", "TslGame.exe"),
    ("FactoryGame", "satisfactory", "Satisfactory", "FactoryGameSteam-Win64-Shipping.exe"),
    ("ShooterGame", "ark", "ARK: Survival", "ArkAscended.exe"),
];
/// Unreal programs that are not games, and VALORANT, whose anti-cheat asks to leave its files alone.
const NOT_GAMES: &[&str] = &["valorant", "epicgameslauncher", "crashreportclient", "unrealengine", "unrealenginelauncher"];

fn steam_root() -> Option<PathBuf> {
    let v = reg::get("HKCU\\Software\\Valve\\Steam", "SteamPath").ok()?;
    v["value"].as_str().map(|p| PathBuf::from(p.replace('/', "\\"))).filter(|p| p.is_dir())
}

/// Every game on this PC whose settings file exists and is understood.
pub fn games() -> Vec<Game> {
    let local = env("LOCALAPPDATA");
    let documents = documents();
    let mut out = Vec::new();
    let mut add = |id: &str, name: &str, path: Option<PathBuf>, format, items, resolution, exes: &[&str]| {
        if let Some(path) = path.filter(|p| p.is_file()) {
            out.push(Game { id: id.into(), name: name.into(), path, format, items, resolution, exes: exes.iter().map(|e| e.to_string()).collect() });
        }
    };
    add("minecraft", "Minecraft Java", Some(env("APPDATA").join(".minecraft\\options.txt")), Format::Colon, MINECRAFT, None, &["javaw.exe"]);
    for (folder, id, name, exe) in UNREAL_GAMES {
        add(id, name, unreal(&local.join(folder)), Format::Ini, UNREAL, None, &[exe]);
    }
    if let Some(steam) = steam_root() {
        let users = std::fs::read_dir(steam.join("userdata")).into_iter().flatten().flatten();
        add("cs2", "Counter-Strike 2", newest(users.map(|u| u.path().join("730\\local\\cfg\\cs2_video.txt")).collect()), Format::Vdf, CS2, None, &["cs2.exe"]);
    }
    let saved = env("USERPROFILE").join("Saved Games\\Respawn\\Apex\\local\\videoconfig.txt");
    add("apex", "Apex Legends", Some(saved), Format::Vdf, APEX, None, &["r5apex.exe", "r5apex_dx12.exe"]);
    let size = Some(("ScreenWidth", "ScreenHeight"));
    add("gta5", "Grand Theft Auto V", Some(documents.join("Rockstar Games\\GTA V\\settings.xml")), Format::XmlAttr, GTA5, size, &["GTA5.exe"]);
    add("gta5-enhanced", "GTA V Enhanced", Some(documents.join("Rockstar Games\\GTAV Enhanced\\settings.xml")), Format::XmlAttr, GTA5, size, &["GTA5_Enhanced.exe"]);
    let rocket = documents.join("My Games\\Rocket League\\TAGame\\Config\\TASystemSettings.ini");
    add("rocket-league", "Rocket League", Some(rocket), Format::Ini, ROCKET_LEAGUE, None, &["RocketLeague.exe"]);
    add("roblox", "Roblox", Some(local.join("Roblox\\GlobalBasicSettings_13.xml")), Format::XmlName, ROBLOX, None, &["RobloxPlayerBeta.exe"]);
    // Any other Unreal game: they all store the same quality groups in the same place.
    for e in std::fs::read_dir(&local).into_iter().flatten().flatten() {
        let folder = e.file_name().to_string_lossy().into_owned();
        if UNREAL_GAMES.iter().any(|g| g.0.eq_ignore_ascii_case(&folder)) || NOT_GAMES.contains(&folder.to_lowercase().as_str()) || !folder.chars().all(|c| c.is_ascii_alphanumeric() || " _-.".contains(c)) {
            continue;
        }
        let Some(path) = unreal(&e.path()) else { continue };
        let known = read(&path).is_ok_and(|(t, _)| locate(&t, Format::Ini, SG, "sg.ShadowQuality").is_some());
        if known {
            let exe = format!("{folder}-Win64-Shipping.exe");
            add(&format!("ue-{}", folder.to_lowercase().replace(' ', "-")), &spaced(&folder), Some(path), Format::Ini, UNREAL, None, &[&exe]);
        }
    }
    out
}

/// "HogwartsLegacy" → "Hogwarts Legacy".
fn spaced(folder: &str) -> String {
    let mut out = String::new();
    let mut lower = false;
    for c in folder.chars() {
        if c.is_uppercase() && lower {
            out.push(' ');
        }
        lower = c.is_lowercase();
        out.push(c);
    }
    out
}

pub fn find(id: &str) -> Option<Game> {
    games().into_iter().find(|g| g.id == id)
}

const SIZES: &[(u32, u32)] = &[
    (3840, 2160), (2560, 1440), (1920, 1080), (1600, 900), (1366, 768), (1280, 720),
    (2560, 1600), (1920, 1200), (1680, 1050), (1440, 900), (1280, 800),
    (3440, 1440), (2560, 1080),
    (1600, 1200), (1280, 960), (1024, 768), (800, 600),
];

/// The next standard size with the same shape that is at most `scale` of the current one, never under
/// 720 lines unless the screen is already there. None: stay as it is.
pub fn smaller(width: u32, height: u32, scale: f64) -> Option<(u32, u32)> {
    let shape = width as f64 / height as f64;
    let limit = height as f64 * scale + 1.0;
    SIZES
        .iter()
        .filter(|(w, h)| ((*w as f64 / *h as f64) - shape).abs() < 0.03 && *h < height && *h >= 720)
        .filter(|(_, h)| *h as f64 <= limit.max(720.0))
        .max_by_key(|(_, h)| *h)
        .copied()
}

fn regular(path: &Path) -> Res<()> {
    let meta = std::fs::symlink_metadata(path).map_err(|_| "config-missing".to_string())?;
    if meta.file_type().is_symlink() || !meta.is_file() || meta.len() > 8 * 1024 * 1024 {
        return Err("config-unsafe".into());
    }
    Ok(())
}

fn read(path: &Path) -> Res<(String, Encoding)> {
    regular(path)?;
    decode(&std::fs::read(path).map_err(|e| e.to_string())?)
}

/// What a level would change in a game right now: [{section,key,old,new,es,en,why}].
pub fn plan(game: &Game, level: usize) -> Res<Vec<Value>> {
    plan_from(game, level, &Value::Null)
}

/// Same, but starting from the values the game had before we changed them (`prior`, as `current` gives it),
/// so a level already applied does not hide what another one would do.
pub fn plan_from(game: &Game, level: usize, prior: &Value) -> Res<Vec<Value>> {
    let (mut text, _) = read(&game.path)?;
    for (section, key, value) in entries(prior).into_iter().filter(|e| !e.2.is_empty()) {
        if let Some(at) = locate(&text, game.format, section, key) {
            text.replace_range(at, value);
        }
    }
    let mut out: Vec<Value> = Vec::new();
    for item in game.items {
        let Some(at) = locate(&text, game.format, item.section, item.key) else { continue };
        let old = &text[at];
        if let Some(new) = wanted(item.levels[level], old) {
            out.push(json!({ "section": item.section, "key": item.key, "old": old, "new": new, "es": item.es, "en": item.en, "why": [item.why.0, item.why.1] }));
        }
    }
    if let (Some((w, h)), true) = (game.resolution, level > 0) {
        let value = |k: &str| locate(&text, game.format, "", k).and_then(|r| text[r].parse::<u32>().ok());
        if let (Some(width), Some(height)) = (value(w), value(h)) {
            if let Some((nw, nh)) = smaller(width, height, if level == 1 { 0.84 } else { 0.67 }) {
                for (key, old, new, es, en) in [(w, width, nw, "Resolución (ancho)", "Resolution (width)"), (h, height, nh, "Resolución (alto)", "Resolution (height)")] {
                    out.push(json!({ "section": "", "key": key, "old": old.to_string(), "new": new.to_string(), "es": es, "en": en, "why": [RESOLUTION.0, RESOLUTION.1] }));
                }
            }
        }
    }
    Ok(out)
}

/// The engine operation that writes a plan.
pub fn op(game: &Game, plan: &[Value]) -> Value {
    let set: Vec<Value> = plan.iter().map(|p| json!({ "section": p["section"], "key": p["key"], "value": p["new"] })).collect();
    json!({ "kind": "file", "path": game.path.to_string_lossy(), "format": game.format.name(), "exes": game.exes, "set": set })
}

// ------------------------------------------------------------------ used by the engine

static BACKUPS: OnceLock<PathBuf> = OnceLock::new();

pub fn set_backup_dir(dir: PathBuf) {
    let _ = BACKUPS.set(dir);
}

fn parts(op: &Value) -> Res<(PathBuf, Format)> {
    let format = Format::of(op["format"].as_str().unwrap_or("")).ok_or("unknown-op")?;
    Ok((PathBuf::from(op["path"].as_str().unwrap_or("")), format))
}

fn entries(op: &Value) -> Vec<(&str, &str, &str)> {
    op["set"]
        .as_array()
        .map(|a| a.iter().map(|v| (v["section"].as_str().unwrap_or(""), v["key"].as_str().unwrap_or(""), v["value"].as_str().unwrap_or(""))).collect())
        .unwrap_or_default()
}

/// The value each key of the operation has now (null when the game no longer has it).
pub fn current(op: &Value) -> Res<Value> {
    let (path, format) = parts(op)?;
    let (text, _) = read(&path)?;
    let set: Vec<Value> = entries(op)
        .into_iter()
        .map(|(section, key, _)| json!({ "section": section, "key": key, "value": locate(&text, format, section, key).map(|r| text[r].to_string()) }))
        .collect();
    Ok(json!({ "set": set }))
}

pub fn matches(op: &Value) -> Res<bool> {
    let now = current(op)?;
    let list = entries(op);
    Ok(!list.is_empty() && list.iter().zip(now["set"].as_array().into_iter().flatten()).all(|((_, _, want), have)| have["value"].as_str().is_some_and(|h| same(h, want))))
}

fn running(op: &Value) -> bool {
    let exes: Vec<String> = op["exes"].as_array().into_iter().flatten().filter_map(|e| e.as_str().map(str::to_lowercase)).collect();
    // javaw.exe also belongs to launchers and other programs: only the one with a Minecraft window counts.
    let java = exes.iter().any(|e| e == "javaw.exe");
    if java {
        return crate::native::app_windows().iter().any(|(pid, title)| title.contains("Minecraft") && crate::native::process_path(*pid).is_some_and(|p| p.to_lowercase().ends_with("javaw.exe")));
    }
    !exes.is_empty() && crate::native::processes().iter().any(|(_, name)| exes.contains(&name.to_lowercase()))
}

pub fn is_running(game: &Game) -> bool {
    running(&json!({ "exes": game.exes }))
}

/// Replaces the given values in the file, leaving every other byte as it was. Keys that are gone are skipped.
fn replace(path: &Path, format: Format, set: &[(&str, &str, &str)]) -> Res<()> {
    let (mut text, encoding) = read(path)?;
    for (section, key, value) in set {
        if value.contains(['"', '<', '>', '\n', '\r']) {
            return Err("config-unsafe".into());
        }
        if let Some(at) = locate(&text, format, section, key) {
            text.replace_range(at, value);
        }
    }
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    let locked = meta.permissions().readonly();
    if locked {
        let mut open = meta.permissions();
        #[allow(clippy::permissions_set_readonly_false)] // Windows only: this is just the read-only attribute.
        open.set_readonly(false);
        std::fs::set_permissions(path, open).map_err(|e| e.to_string())?;
    }
    let written = std::fs::write(path, encode(&text, encoding)).map_err(|e| e.to_string());
    if locked {
        let _ = std::fs::set_permissions(path, meta.permissions());
    }
    written
}

pub fn write(op: &Value) -> Res<Value> {
    let (path, format) = parts(op)?;
    if running(op) {
        return Err("game-running".into());
    }
    regular(&path)?;
    let mut backup = Value::Null;
    if let Some(dir) = BACKUPS.get() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let copy = dir.join(format!("{stamp}-{}", path.file_name().unwrap_or_default().to_string_lossy()));
        let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
        std::fs::write(&copy, bytes).map_err(|e| e.to_string())?;
        backup = json!(copy.to_string_lossy());
    }
    replace(&path, format, &entries(op))?;
    Ok(json!({ "backup": backup }))
}

/// Puts the old values back. If the file is gone (game uninstalled) there is nothing to do.
pub fn undo(op: &Value, prior: &Value) -> Res<()> {
    let (path, format) = parts(op)?;
    if !path.exists() {
        return Ok(());
    }
    if running(op) {
        return Err("game-running".into());
    }
    replace(&path, format, &entries(&json!({ "set": prior["set"].as_array().into_iter().flatten().filter(|v| v["value"].is_string()).collect::<Vec<_>>() })))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, bytes: &[u8]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bear-cfg-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("settings.txt");
        std::fs::write(&p, bytes).unwrap();
        p
    }

    fn game(path: PathBuf, format: Format, items: &'static [Item]) -> Game {
        Game { id: "x".into(), name: "x".into(), path, format, items, resolution: None, exes: vec![] }
    }

    /// Applies a level, checks it holds, undoes it and checks the file is byte for byte the same.
    fn round_trip(name: &str, original: &[u8], format: Format, items: &'static [Item]) -> String {
        let path = file(name, original);
        let g = game(path.clone(), format, items);
        let changes = plan(&g, 2).unwrap();
        assert!(!changes.is_empty(), "{name}: nothing to change");
        let o = op(&g, &changes);
        let prior = current(&o).unwrap();
        assert!(!matches(&o).unwrap());
        write(&o).unwrap();
        assert!(matches(&o).unwrap(), "{name}: not applied");
        assert!(plan(&g, 2).unwrap().is_empty(), "{name}: a second pass still finds changes");
        assert_eq!(plan_from(&g, 2, &prior).unwrap(), changes, "{name}: the preview forgets the original values");
        let after = decode(&std::fs::read(&path).unwrap()).unwrap().0;
        undo(&o, &prior).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), original, "{name}: undo is not exact");
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
        after
    }

    #[test]
    fn minecraft_keeps_keys_quotes_and_line_endings() {
        let original = b"version:5023\r\nao:true\r\nrenderDistance:16\r\nsimulationDistance:4\r\ngraphicsPreset:\"fancy\"\r\nrenderClouds:\"true\"\r\nmaxFps:120\r\nentityDistanceScaling:1.0\r\nkey_key.attack:key.mouse.left\r\n";
        let after = round_trip("mc", original, Format::Colon, MINECRAFT);
        assert!(after.contains("renderDistance:6\r\n") && after.contains("simulationDistance:4\r\n"), "{after}");
        assert!(after.contains("graphicsPreset:\"custom\"\r\n") && after.contains("renderClouds:\"false\"\r\n"), "{after}");
        assert!(after.contains("entityDistanceScaling:0.5\r\n") && after.contains("maxFps:260") && after.contains("key_key.attack:key.mouse.left\r\n"), "{after}");
    }

    #[test]
    fn unreal_changes_the_right_section_and_never_raises() {
        let original = "[/Script/FortniteGame.FortGameUserSettings]\r\nbUseVSync=True\r\nFrameRateLimit=60.000000\r\nbMotionBlur=False\r\nsg.ShadowQuality=9\r\n\r\n[ScalabilityGroups]\r\nsg.ResolutionQuality=100.000000\r\nsg.ShadowQuality=3\r\nsg.TextureQuality=0\r\n\r\n[D3DRHIPreference]\r\nPreferredRHI=dx12\r\nPreferredFeatureLevel=sm6\r\n";
        let after = round_trip("ue", original.as_bytes(), Format::Ini, UNREAL);
        assert!(after.contains("sg.ShadowQuality=9\r\n") && after.contains("sg.ShadowQuality=0\r\n"), "{after}");
        assert!(after.contains("sg.ResolutionQuality=67.000000") && after.contains("sg.TextureQuality=0\r\n"), "{after}");
        assert!(after.contains("bUseVSync=False") && after.contains("FrameRateLimit=0.000000") && after.contains("PreferredFeatureLevel=es31") && after.contains("PreferredRHI=dx12"), "{after}");
    }

    #[test]
    fn valve_files() {
        let original = b"\"video.cfg\"\n{\n\t\"setting.msaa_samples\"\t\t\"8\"\n\t\"setting.videocfg_shadow_quality\"\t\t\"3\"\n\t\"setting.videocfg_fsr_detail\"\t\t\"0\"\n\t\"setting.defaultres\"\t\t\"1920\"\n}\n";
        let after = round_trip("cs2", original, Format::Vdf, CS2);
        assert!(after.contains("\"setting.msaa_samples\"\t\t\"0\"") && after.contains("\"setting.videocfg_fsr_detail\"\t\t\"3\"") && after.contains("\"1920\""), "{after}");
    }

    #[test]
    fn gta_and_roblox_files() {
        let gta = b"<?xml version=\"1.0\"?>\n<Settings>\n  <graphics>\n    <MSAAFragments value=\"4\" />\n    <MSAA value=\"4\" />\n    <LodScale value=\"1.000000\" />\n    <DoF value=\"true\" />\n  </graphics>\n</Settings>\n";
        let after = round_trip("gta", gta, Format::XmlAttr, GTA5);
        assert!(after.contains("<MSAAFragments value=\"4\"") && after.contains("<MSAA value=\"0\"") && after.contains("<LodScale value=\"0.000000\"") && after.contains("<DoF value=\"false\""), "{after}");
        let roblox = b"<roblox><Properties><int name=\"FramerateCap\">-1</int><token name=\"SavedQualityLevel\">0</token></Properties></roblox>";
        let after = round_trip("roblox", roblox, Format::XmlName, ROBLOX);
        assert!(after.contains("\"FramerateCap\">240<") && after.contains("\"SavedQualityLevel\">1<"), "{after}");
    }

    #[test]
    fn other_encodings_survive() {
        let utf16: Vec<u8> = [0xFF, 0xFE].into_iter().chain("[ScalabilityGroups]\r\nsg.ShadowQuality=3\r\nName=Ñandú\r\n".encode_utf16().flat_map(u16::to_le_bytes)).collect();
        round_trip("utf16", &utf16, Format::Ini, UNREAL);
        round_trip("ansi", b"[ScalabilityGroups]\r\nName=\xD1and\xFA\r\nsg.ShadowQuality=3\r\n", Format::Ini, UNREAL);
        round_trip("bom", b"\xEF\xBB\xBF[ScalabilityGroups]\nsg.ShadowQuality=3", Format::Ini, UNREAL);
        assert_eq!(decode(&[0xFE, 0xFF, 0, 65]).unwrap_err(), "config-encoding");
    }

    #[test]
    fn a_read_only_file_stays_read_only() {
        let path = file("ro", b"renderDistance:32\n");
        let mut p = std::fs::metadata(&path).unwrap().permissions();
        p.set_readonly(true);
        std::fs::set_permissions(&path, p.clone()).unwrap();
        let g = game(path.clone(), Format::Colon, MINECRAFT);
        write(&op(&g, &plan(&g, 1).unwrap())).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"renderDistance:8\n");
        assert!(std::fs::metadata(&path).unwrap().permissions().readonly());
        #[allow(clippy::permissions_set_readonly_false)]
        p.set_readonly(false);
        std::fs::set_permissions(&path, p).unwrap();
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_missing_key_is_never_added_and_a_missing_file_can_be_undone() {
        let path = file("gone", b"fov:0.5\n");
        let g = game(path.clone(), Format::Colon, MINECRAFT);
        assert!(plan(&g, 2).unwrap().is_empty());
        let o = json!({ "kind": "file", "path": path.to_string_lossy(), "format": "colon", "exes": [], "set": [{ "section": "", "key": "renderDistance", "value": "6" }] });
        assert!(!matches(&o).unwrap());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
        undo(&o, &json!({ "set": [{ "section": "", "key": "renderDistance", "value": "16" }] })).unwrap();
        assert_eq!(write(&o).unwrap_err(), "config-missing");
    }

    #[test]
    fn values_that_would_break_the_file_are_refused() {
        let path = file("inject", b"renderDistance:16\n");
        let o = json!({ "kind": "file", "path": path.to_string_lossy(), "format": "colon", "exes": [], "set": [{ "section": "", "key": "renderDistance", "value": "6\nmaxFps:1" }] });
        assert_eq!(write(&o).unwrap_err(), "config-unsafe");
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn smaller_sizes_keep_the_shape() {
        assert_eq!(smaller(1920, 1080, 0.84), Some((1600, 900)));
        assert_eq!(smaller(1920, 1080, 0.67), Some((1280, 720)));
        assert_eq!(smaller(1280, 720, 0.67), None);
        assert_eq!(smaller(3440, 1440, 0.84), Some((2560, 1080)));
        assert_eq!(smaller(1920, 1200, 0.67), Some((1280, 800)));
    }

    #[test]
    fn heavier_levels_never_change_less() {
        for items in [MINECRAFT, UNREAL, ROCKET_LEAGUE, CS2, APEX, GTA5, ROBLOX] {
            for i in items {
                for pair in i.levels.windows(2) {
                    let ok = match (pair[0], pair[1]) {
                        (AtMost(a), AtMost(b)) | (AtMostOrAuto(a), AtMostOrAuto(b)) => b <= a,
                        (AtLeast(a), AtLeast(b)) => b >= a,
                        (Down(_, a), Down(_, b)) => b >= a,
                        (Keep, _) | (Set(_), Set(_)) | (NoLimit, NoLimit) => true,
                        _ => false,
                    };
                    assert!(ok, "{}: a heavier level is lighter", i.key);
                }
            }
        }
    }

    #[test]
    fn names_are_readable() {
        assert_eq!(spaced("HogwartsLegacy"), "Hogwarts Legacy");
        assert_eq!(spaced("SB"), "SB");
    }
}
