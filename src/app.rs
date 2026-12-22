use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Label, Margin,
    Pos2, Rect, RichText, ScrollArea, Sense, Shape, Stroke, StrokeKind, Ui,
};
use serde::{Deserialize, Serialize};

use crate::data::{bank, key_label, objective_title, Bank, Section, OBJECTIVES};
use crate::update::{self, UpdateHandle, UpdateState};

// ---------------------------------------------------------------------------
// Palette: tema claro y tema oscuro (el tema oscuro se activa con el botón)
// ---------------------------------------------------------------------------
use std::sync::atomic::{AtomicBool, Ordering};

static DARK_THEME: AtomicBool = AtomicBool::new(false);

fn dark() -> bool {
    DARK_THEME.load(Ordering::Relaxed)
}

pub fn is_dark_theme() -> bool {
    dark()
}

pub fn set_dark_theme(on: bool) {
    DARK_THEME.store(on, Ordering::Relaxed);
}

fn c_bg() -> Color32 {
    if dark() { Color32::from_rgb(15, 20, 27) } else { Color32::from_rgb(244, 246, 248) }
}
fn c_card() -> Color32 {
    if dark() { Color32::from_rgb(24, 31, 42) } else { Color32::WHITE }
}
fn c_navy() -> Color32 {
    if dark() { Color32::from_rgb(236, 242, 249) } else { Color32::from_rgb(14, 30, 51) }
}
fn c_text() -> Color32 {
    if dark() { Color32::from_rgb(224, 232, 242) } else { Color32::from_rgb(20, 36, 58) }
}
fn c_muted() -> Color32 {
    if dark() { Color32::from_rgb(150, 166, 187) } else { Color32::from_rgb(92, 108, 128) }
}
fn c_border() -> Color32 {
    if dark() { Color32::from_rgb(48, 60, 78) } else { Color32::from_rgb(228, 233, 240) }
}
fn c_soft() -> Color32 {
    if dark() { Color32::from_rgb(31, 40, 53) } else { Color32::from_rgb(247, 249, 251) }
}
fn c_soft_2() -> Color32 {
    if dark() { Color32::from_rgb(43, 54, 70) } else { Color32::from_rgb(238, 242, 247) }
}
fn c_green() -> Color32 {
    if dark() { Color32::from_rgb(46, 184, 110) } else { Color32::from_rgb(22, 150, 84) }
}
fn c_green_tint() -> Color32 {
    if dark() { Color32::from_rgb(22, 52, 39) } else { Color32::from_rgb(240, 250, 244) }
}
fn c_green_bg() -> Color32 {
    if dark() { Color32::from_rgb(27, 62, 46) } else { Color32::from_rgb(231, 246, 238) }
}
fn c_green_line() -> Color32 {
    if dark() { Color32::from_rgb(66, 196, 130) } else { Color32::from_rgb(56, 170, 112) }
}
fn c_red() -> Color32 {
    if dark() { Color32::from_rgb(245, 112, 112) } else { Color32::from_rgb(190, 40, 40) }
}
fn c_red_bg() -> Color32 {
    if dark() { Color32::from_rgb(66, 30, 32) } else { Color32::from_rgb(253, 236, 236) }
}
fn c_red_line() -> Color32 {
    if dark() { Color32::from_rgb(150, 72, 72) } else { Color32::from_rgb(240, 170, 170) }
}
fn c_blue() -> Color32 {
    if dark() {
        Color32::from_rgb(59, 130, 246)
    } else {
        Color32::from_rgb(37, 99, 235)
    }
}

fn c_amber() -> Color32 {
    if dark() { Color32::from_rgb(240, 184, 90) } else { Color32::from_rgb(176, 98, 8) }
}
fn c_amber_bg() -> Color32 {
    if dark() { Color32::from_rgb(64, 48, 20) } else { Color32::from_rgb(254, 243, 205) }
}
fn c_amber_line() -> Color32 {
    if dark() { Color32::from_rgb(120, 92, 40) } else { Color32::from_rgb(248, 222, 150) }
}
fn c_ok_text() -> Color32 {
    if dark() { Color32::from_rgb(150, 230, 182) } else { Color32::from_rgb(16, 78, 48) }
}
fn c_bad_text() -> Color32 {
    if dark() { Color32::from_rgb(250, 172, 172) } else { Color32::from_rgb(120, 28, 28) }
}

// ---------------------------------------------------------------------------
// Fonts
// ---------------------------------------------------------------------------
fn fam_bold() -> FontFamily {
    FontFamily::Name("bold".into())
}
fn fam_semi() -> FontFamily {
    FontFamily::Name("semibold".into())
}
fn fam_med() -> FontFamily {
    FontFamily::Name("medium".into())
}

fn f_bold(size: f32) -> FontId {
    FontId::new(size, fam_bold())
}
fn f_semi(size: f32) -> FontId {
    FontId::new(size, fam_semi())
}
fn f_med(size: f32) -> FontId {
    FontId::new(size, fam_med())
}
fn f_reg(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

fn btext(s: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(s).font(f_bold(size)).color(color)
}
fn stext(s: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(s).font(f_semi(size)).color(color)
}
fn mtext(s: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(s).font(f_med(size)).color(color)
}
fn rtext(s: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(s).font(f_reg(size)).color(color)
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "pop_reg".into(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fonts/Poppins-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "pop_med".into(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fonts/Poppins-Medium.ttf"
        ))),
    );
    fonts.font_data.insert(
        "pop_semi".into(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fonts/Poppins-SemiBold.ttf"
        ))),
    );
    fonts.font_data.insert(
        "pop_bold".into(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fonts/Poppins-Bold.ttf"
        ))),
    );
    let fallback = || vec!["pop_reg".to_string(), "Ubuntu-Light".to_string()];
    if let Some(fam) = fonts.families.get_mut(&FontFamily::Proportional) {
        fam.insert(0, "pop_reg".into());
    }
    let mut bold = vec!["pop_bold".to_string()];
    bold.extend(fallback());
    fonts.families.insert(fam_bold(), bold);
    let mut semi = vec!["pop_semi".to_string()];
    semi.extend(fallback());
    fonts.families.insert(fam_semi(), semi);
    let mut med = vec!["pop_med".to_string()];
    med.extend(fallback());
    fonts.families.insert(fam_med(), med);
    ctx.set_fonts(fonts);
}

// ---------------------------------------------------------------------------
// Persistence
// ---------------------------------------------------------------------------
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
struct Persisted {
    history: Vec<HistoryEntry>,
    failed: Vec<u32>,
    /// Partidas empezadas y no terminadas, para continuarlas después.
    saved_games: Vec<SavedGame>,
    /// Preguntas guardadas para repasar después.
    saved_questions: Vec<u32>,
    immediate: bool,
    /// None = usar el tema del sistema; Some("dark") / Some("light") = elegido con el botón.
    theme: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
struct HistoryEntry {
    ts: i64,
    title: String,
    kind: String,
    immediate: bool,
    total: usize,
    correct: usize,
    wrong: usize,
    blank: usize,
    score: f32,
    passed: bool,
}

#[derive(Serialize, Deserialize, Clone)]
struct SavedGame {
    key: i64,
    ts: i64,
    title: String,
    kind: String,
    qids: Vec<u32>,
    #[serde(default)]
    answers: Vec<Option<u8>>,
    scoring: usize,
    time_limit_secs: u64,
    elapsed_secs: u64,
    #[serde(default)]
    cur: usize,
    #[serde(default)]
    immediate: bool,
}

// ---------------------------------------------------------------------------
// App state
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Home,
    Practice,
    Session,
    Result,
    History,
    SavedGames,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ExamType {
    Mercancias,
    Viajeros,
}

impl ExamType {
    fn label(self) -> &'static str {
        match self {
            Self::Mercancias => "Mercancías",
            Self::Viajeros => "Viajeros",
        }
    }
    fn full_label(self) -> &'static str {
        match self {
            Self::Mercancias => "Mercancías C / C+E",
            Self::Viajeros => "Viajeros D",
        }
    }
    fn vehicle_sub(self) -> &'static str {
        match self {
            Self::Mercancias => "Camión C / C+E",
            Self::Viajeros => "Autobús D",
        }
    }
    fn sections(self) -> [Section; 2] {
        match self {
            Self::Mercancias => [Section::S1, Section::S2],
            Self::Viajeros => [Section::S1, Section::S3],
        }
    }
    fn specialty_section(self) -> Section {
        match self {
            Self::Mercancias => Section::S2,
            Self::Viajeros => Section::S3,
        }
    }
    fn sections_label(self) -> &'static str {
        match self {
            Self::Mercancias => "Sección 1ª + Sección 2ª",
            Self::Viajeros => "Sección 1ª + Sección 3ª",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Modality {
    Inicial,
    InicialPrimeras,
    Ampliacion,
}

impl Modality {
    fn label(self) -> &'static str {
        match self {
            Self::Inicial => "CAP inicial",
            Self::InicialPrimeras => "CAP inicial · Primeras 25",
            Self::Ampliacion => "Ampliación / promoción",
        }
    }
    fn sub(self) -> &'static str {
        match self {
            Self::Inicial => "100 preguntas · 2 horas",
            Self::InicialPrimeras => "100 + 3 · 25 primeras de la especialidad",
            Self::Ampliacion => "25 preguntas · 30 minutos",
        }
    }
    fn scoring(self) -> usize {
        match self {
            Self::Inicial | Self::InicialPrimeras => 100,
            Self::Ampliacion => 25,
        }
    }
    fn reserve(self) -> usize {
        match self {
            Self::Inicial | Self::InicialPrimeras => 3,
            Self::Ampliacion => 0,
        }
    }
    fn time_limit(self) -> u64 {
        match self {
            Self::Inicial | Self::InicialPrimeras => 120 * 60,
            Self::Ampliacion => 30 * 60,
        }
    }
    fn rules_line(self) -> &'static str {
        match self {
            Self::Inicial | Self::InicialPrimeras => {
                "103 preguntas: 75 comunes + 25 de especialidad + 3 de reserva · +1 acierto, -0,5 error · mínimo 50 puntos"
            }
            Self::Ampliacion => {
                "25 preguntas de especialidad · +1 acierto, -0,5 error, 0 en blanco · mínimo 12,5 puntos"
            }
        }
    }
    fn structure_line(self, t: ExamType, mixed: bool) -> String {
        match self {
            Self::Inicial => format!(
                "Estructura: 75 preguntas de la parte común + 25 de {} + 3 de reserva. Siempre sale al menos 1 pregunta de cada objetivo del temario oficial.",
                t.label().to_lowercase()
            ),
            Self::InicialPrimeras => format!(
                "Estructura: las 25 primeras preguntas de {} + 75 de la parte común + 3 de reserva. {}",
                t.label().to_lowercase(),
                if mixed {
                    "Las 25 de especialidad van mezcladas en las 100."
                } else {
                    "Las 25 de especialidad van al principio, en el orden del banco."
                }
            ),
            Self::Ampliacion => format!(
                "Estructura: 25 preguntas de {} con al menos 1 pregunta de cada objetivo de la especialidad.",
                t.label().to_lowercase()
            ),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CountChoice {
    TwentyFive,
    Fifty,
    Hundred,
    All,
}

impl CountChoice {
    fn label(self) -> &'static str {
        match self {
            Self::TwentyFive => "25",
            Self::Fifty => "50",
            Self::Hundred => "100",
            Self::All => "Todas",
        }
    }
    fn amount(self, available: usize) -> usize {
        match self {
            Self::TwentyFive => 25,
            Self::Fifty => 50,
            Self::Hundred => 100,
            Self::All => available,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SessionKind {
    Exam(ExamType, Modality),
    Practice,
    Review,
    Saved,
}

impl SessionKind {
    fn history_label(self) -> &'static str {
        match self {
            Self::Exam(_, _) => "Simulacro",
            Self::Practice => "Práctica",
            Self::Review => "Repaso",
            Self::Saved => "Guardadas",
        }
    }
    fn key(self) -> String {
        match self {
            Self::Exam(t, m) => format!(
                "exam:{}:{}",
                if t == ExamType::Viajeros { "v" } else { "m" },
                match m {
                    Modality::Ampliacion => "a",
                    Modality::InicialPrimeras => "p",
                    Modality::Inicial => "i",
                }
            ),
            Self::Practice => "practice".to_string(),
            Self::Review => "review".to_string(),
            Self::Saved => "saved".to_string(),
        }
    }
    fn from_key(s: &str) -> Self {
        let parts: Vec<&str> = s.split(':').collect();
        match parts.as_slice() {
            ["exam", t, m] => Self::Exam(
                if *t == "v" { ExamType::Viajeros } else { ExamType::Mercancias },
                match *m {
                    "a" => Modality::Ampliacion,
                    "p" => Modality::InicialPrimeras,
                    _ => Modality::Inicial,
                },
            ),
            ["review"] => Self::Review,
            ["saved"] => Self::Saved,
            _ => Self::Practice,
        }
    }
}

struct Session {
    title: String,
    kind: SessionKind,
    immediate: bool,
    qids: Vec<usize>,
    answers: Vec<Option<u8>>,
    scoring: usize,
    time_limit_secs: u64,
    cur: usize,
    started: Instant,
    elapsed_secs: u64,
    confirm_finish: bool,
    review_all: bool,
    /// Corrección inmediata: instante en que se pasa solo a la siguiente pregunta
    /// tras responder (0,5 s si es correcta y 1,5 s si es incorrecta).
    advance_at: Option<Instant>,
    /// Identificador de la partida guardada asociada.
    saved_key: i64,
    /// Mostrar el mapa de preguntas.
    show_map: bool,
}

impl Session {
    fn new(
        title: String,
        kind: SessionKind,
        qids: Vec<usize>,
        scoring: usize,
        immediate: bool,
        time_limit_secs: u64,
    ) -> Self {
        let n = qids.len();
        Self {
            title,
            kind,
            immediate,
            qids,
            answers: vec![None; n],
            scoring,
            time_limit_secs,
            cur: 0,
            started: Instant::now(),
            elapsed_secs: 0,
            confirm_finish: false,
            review_all: false,
            advance_at: None,
            saved_key: now_ts(),
            show_map: false,
        }
    }
}

/// Milisegundos que se espera antes de pasar a la siguiente pregunta en corrección inmediata.
const AUTO_NEXT_RIGHT_MS: u64 = 500;
const AUTO_NEXT_WRONG_MS: u64 = 1500;

pub struct CapApp {
    bank: &'static Bank,
    data_dir: Option<PathBuf>,
    persisted: Persisted,
    screen: Screen,
    home_type: ExamType,
    home_modality: Modality,
    /// En «CAP inicial · Primeras 25»: las 25 de especialidad van mezcladas en las 100.
    home_mixed: bool,
    practice_sel: Vec<&'static str>,
    practice_open: Vec<Section>,
    practice_count: CountChoice,
    session: Option<Session>,
    scroll_top: bool,
    review_only_failed: bool,
    history_confirm_clear: bool,
    reset_confirm: bool,
    logo: egui::TextureHandle,
    update: UpdateHandle,
    /// El usuario pulsó «Más tarde» en la actualización descargada: no se instala sola en esta sesión.
    update_snoozed: bool,
}

impl CapApp {
    pub fn new(cc: &eframe::CreationContext<'_>, data_dir: Option<PathBuf>) -> Self {
        setup_fonts(&cc.egui_ctx);
        setup_style(&cc.egui_ctx);
        let logo = cc.egui_ctx.load_texture(
            "app_logo",
            egui::ColorImage::from_rgba_unmultiplied(
                [128, 128],
                include_bytes!("../assets/icon_128.rgba"),
            ),
            egui::TextureOptions::LINEAR,
        );
        let bk = bank();
        let persisted: Persisted = data_dir
            .as_ref()
            .and_then(|d| std::fs::read_to_string(d.join("cap_state.json")).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        match persisted.theme.as_deref() {
            Some("dark") => {
                set_dark_theme(true);
                cc.egui_ctx.set_theme(egui::ThemePreference::Dark);
            }
            Some("light") => {
                set_dark_theme(false);
                cc.egui_ctx.set_theme(egui::ThemePreference::Light);
            }
            _ => {
                cc.egui_ctx.set_theme(egui::ThemePreference::System);
                if let Some(sys) = cc.egui_ctx.system_theme() {
                    set_dark_theme(sys == egui::Theme::Dark);
                }
            }
        }
        setup_style(&cc.egui_ctx);
        Self {
            logo,
            bank: bk,
            data_dir,
            persisted,
            screen: Screen::Home,
            home_type: ExamType::Mercancias,
            home_modality: Modality::InicialPrimeras,
            home_mixed: true,
            practice_sel: Vec::new(),
            practice_open: vec![Section::S1],
            practice_count: CountChoice::TwentyFive,
            session: None,
            scroll_top: false,
            review_only_failed: false,
            history_confirm_clear: false,
            reset_confirm: false,
            update: update::start_check(cc.egui_ctx.clone()),
            update_snoozed: false,
        }
    }

    fn save_persisted(&self) {
        if let Some(dir) = &self.data_dir {
            let _ = std::fs::create_dir_all(dir);
            if let Ok(json) = serde_json::to_string_pretty(&self.persisted) {
                let _ = std::fs::write(dir.join("cap_state.json"), json);
            }
        }
    }

    /// Guarda (o actualiza) la partida en curso en la lista de partidas guardadas.
    fn persist_current_session(&mut self) {
        let Some(sess) = self.session.as_ref() else {
            return;
        };
        let elapsed = if sess.time_limit_secs > 0 {
            sess.started.elapsed().as_secs().min(sess.time_limit_secs)
        } else {
            sess.started.elapsed().as_secs()
        };
        let game = SavedGame {
            key: sess.saved_key,
            ts: now_ts(),
            title: sess.title.clone(),
            kind: sess.kind.key(),
            qids: sess.qids.iter().map(|i| self.bank.questions[*i].cod).collect(),
            answers: sess.answers.clone(),
            scoring: sess.scoring,
            time_limit_secs: sess.time_limit_secs,
            elapsed_secs: elapsed,
            cur: sess.cur,
            immediate: sess.immediate,
        };
        self.persisted.saved_games.retain(|g| g.key != game.key);
        self.persisted.saved_games.insert(0, game);
        self.persisted.saved_games.truncate(12);
        self.save_persisted();
    }

    fn resume_game(&mut self, key: i64) {
        let Some(g) = self
            .persisted
            .saved_games
            .iter()
            .find(|g| g.key == key)
            .cloned()
        else {
            return;
        };
        let mut qids = Vec::new();
        let mut answers = Vec::new();
        for (i, cod) in g.qids.iter().enumerate() {
            if let Some(&idx) = self.bank.by_cod.get(cod) {
                qids.push(idx);
                answers.push(g.answers.get(i).copied().flatten());
            }
        }
        if qids.is_empty() {
            return;
        }
        let n = qids.len();
        let mut s = Session::new(
            g.title.clone(),
            SessionKind::from_key(&g.kind),
            qids,
            g.scoring.min(n),
            g.immediate,
            g.time_limit_secs,
        );
        s.saved_key = g.key;
        s.answers = answers;
        s.cur = g.cur.min(n - 1);
        let elapsed = if s.time_limit_secs > 0 {
            g.elapsed_secs
                .min(s.time_limit_secs.saturating_sub(1))
        } else {
            g.elapsed_secs
        };
        s.started = Instant::now()
            .checked_sub(Duration::from_secs(elapsed))
            .unwrap_or_else(Instant::now);
        self.session = Some(s);
        self.scroll_top = true;
        self.screen = Screen::Session;
    }

    fn start_saved_questions(&mut self) {
        let mut idx: Vec<usize> = self
            .persisted
            .saved_questions
            .iter()
            .filter_map(|c| self.bank.by_cod.get(c).copied())
            .collect();
        if idx.is_empty() {
            return;
        }
        let mut rng = Rng::new(seed());
        shuffle(&mut idx, &mut rng);
        let n = idx.len();
        self.session = Some(Session::new(
            "Preguntas guardadas".to_string(),
            SessionKind::Saved,
            idx,
            n,
            self.persisted.immediate,
            0,
        ));
        self.scroll_top = true;
        self.screen = Screen::Session;
        self.persist_current_session();
    }

    fn pool_count(&self, t: ExamType, m: Modality) -> usize {
        self.bank
            .questions
            .iter()
            .filter(|q| match m {
                Modality::Inicial | Modality::InicialPrimeras => t.sections().contains(&q.section),
                Modality::Ampliacion => q.section == t.specialty_section(),
            })
            .count()
    }

    // -- session starters ---------------------------------------------------
    fn start_exam(&mut self, t: ExamType, m: Modality) {
        self.start_exam_mixed(t, m, self.home_mixed);
    }

    fn start_exam_mixed(&mut self, t: ExamType, m: Modality, mixed: bool) {
        let mut rng = Rng::new(seed());
        let mut scoring_ids: Vec<usize> = Vec::new();
        let mut reserve_ids: Vec<usize> = Vec::new();
        match m {
            Modality::Inicial => {
                // 75 preguntas de la parte común (Sección 1ª) + 25 de la especialidad.
                // En cada parte hay al menos 1 pregunta de cada objetivo del temario.
                scoring_ids.extend(select_by_objectives(self.bank, Section::S1, 75, &mut rng));
                scoring_ids.extend(select_by_objectives(
                    self.bank,
                    t.specialty_section(),
                    25,
                    &mut rng,
                ));
                shuffle(&mut scoring_ids, &mut rng);
                // 3 preguntas de reserva: 2 comunes + 1 de especialidad (no puntúan).
                let mut extra_common = select_random(self.bank, Section::S1, 2, &scoring_ids, &mut rng);
                let mut extra_spec = select_random(
                    self.bank,
                    t.specialty_section(),
                    1,
                    &scoring_ids,
                    &mut rng,
                );
                reserve_ids.append(&mut extra_common);
                reserve_ids.append(&mut extra_spec);
                shuffle(&mut reserve_ids, &mut rng);
            }
            Modality::InicialPrimeras => {
                // 75 comunes (al menos 1 por objetivo) + las 25 primeras preguntas
                // de la sección específica, en el orden del banco.
                let spec_ids: Vec<usize> = self
                    .bank
                    .questions
                    .iter()
                    .enumerate()
                    .filter(|(_, q)| q.section == t.specialty_section())
                    .map(|(i, _)| i)
                    .take(25)
                    .collect();
                let mut common = select_by_objectives(self.bank, Section::S1, 75, &mut rng);
                if mixed {
                    scoring_ids.extend(common.drain(..));
                    scoring_ids.extend(spec_ids);
                    shuffle(&mut scoring_ids, &mut rng);
                } else {
                    scoring_ids.extend(spec_ids);
                    shuffle(&mut common, &mut rng);
                    scoring_ids.extend(common);
                }
                // 3 preguntas de reserva: 2 comunes + 1 de especialidad (no puntúan).
                let mut extra_common = select_random(self.bank, Section::S1, 2, &scoring_ids, &mut rng);
                let mut extra_spec = select_random(
                    self.bank,
                    t.specialty_section(),
                    1,
                    &scoring_ids,
                    &mut rng,
                );
                reserve_ids.append(&mut extra_common);
                reserve_ids.append(&mut extra_spec);
                shuffle(&mut reserve_ids, &mut rng);
            }
            Modality::Ampliacion => {
                // Ampliación a la otra modalidad: 25 preguntas de la nueva especialidad,
                // con al menos 1 pregunta de cada objetivo.
                scoring_ids.extend(select_by_objectives(
                    self.bank,
                    t.specialty_section(),
                    25,
                    &mut rng,
                ));
                shuffle(&mut scoring_ids, &mut rng);
            }
        }
        let mut idx = scoring_ids;
        idx.extend(reserve_ids);
        let scoring = idx.len().min(m.scoring());
        self.session = Some(Session::new(
            format!("Simulacro · {} · {}", t.label(), m.label()),
            SessionKind::Exam(t, m),
            idx,
            scoring,
            self.persisted.immediate,
            m.time_limit(),
        ));
        self.scroll_top = true;
        self.screen = Screen::Session;
        self.persist_current_session();
    }

    fn practice_pool(&self) -> Vec<usize> {
        self.bank
            .questions
            .iter()
            .enumerate()
            .filter(|(_, q)| self.practice_sel.contains(&q.objective))
            .map(|(i, _)| i)
            .collect()
    }

    fn practice_title(&self) -> String {
        if self.practice_sel.len() == 1 {
            let k = self.practice_sel[0];
            return format!("{} · {}", key_label(k), objective_title(k));
        }
        let mut secs: Vec<Section> = OBJECTIVES
            .iter()
            .filter(|o| self.practice_sel.contains(&o.key))
            .map(|o| o.section)
            .collect();
        secs.sort_by_key(|s| section_order(*s));
        secs.dedup();
        if secs.len() == 1 {
            section_title(secs[0]).to_string()
        } else {
            "Práctica por objetivos".to_string()
        }
    }

    fn start_practice(&mut self) {
        let mut pool = self.practice_pool();
        if pool.is_empty() {
            return;
        }
        let n = self.practice_count.amount(pool.len()).min(pool.len());
        let mut rng = Rng::new(seed());
        shuffle(&mut pool, &mut rng);
        pool.truncate(n);
        let title = self.practice_title();
        self.session = Some(Session::new(
            title,
            SessionKind::Practice,
            pool,
            n,
            self.persisted.immediate,
            0,
        ));
        self.scroll_top = true;
        self.screen = Screen::Session;
        self.persist_current_session();
    }

    fn start_review(&mut self) {
        let mut idx: Vec<usize> = self
            .persisted
            .failed
            .iter()
            .filter_map(|c| self.bank.by_cod.get(c).copied())
            .collect();
        if idx.is_empty() {
            return;
        }
        let mut rng = Rng::new(seed());
        shuffle(&mut idx, &mut rng);
        let n = idx.len();
        self.session = Some(Session::new(
            "Repaso de fallos".to_string(),
            SessionKind::Review,
            idx,
            n,
            self.persisted.immediate,
            0,
        ));
        self.scroll_top = true;
        self.screen = Screen::Session;
        self.persist_current_session();
    }

    fn finish_session(&mut self) {
        let bank = self.bank;
        let saved_key = self.session.as_ref().map(|s| s.saved_key);
        let Some(sess) = self.session.as_mut() else {
            return;
        };
        let mut elapsed = sess.started.elapsed().as_secs();
        if sess.time_limit_secs > 0 {
            elapsed = elapsed.min(sess.time_limit_secs);
        }
        sess.elapsed_secs = elapsed;
        let mut correct = 0usize;
        let mut wrong = 0usize;
        let mut blank = 0usize;
        let mut fixed: Vec<u32> = Vec::new();
        let mut failed_now: Vec<u32> = Vec::new();
        for i in 0..sess.scoring.min(sess.qids.len()) {
            let q = &bank.questions[sess.qids[i]];
            match sess.answers[i] {
                Some(a) if a == q.answer => {
                    correct += 1;
                    fixed.push(q.cod);
                }
                Some(_) => {
                    wrong += 1;
                    failed_now.push(q.cod);
                }
                None => blank += 1,
            }
        }
        let score = correct as f32 - 0.5 * wrong as f32;
        let passed = score >= sess.scoring as f32 * 0.5;
        self.persisted.failed.retain(|c| !fixed.contains(c));
        for c in failed_now {
            if !self.persisted.failed.contains(&c) {
                self.persisted.failed.push(c);
            }
        }
        self.persisted.history.push(HistoryEntry {
            ts: now_ts(),
            title: sess.title.clone(),
            kind: sess.kind.history_label().to_string(),
            immediate: sess.immediate,
            total: sess.scoring,
            correct,
            wrong,
            blank,
            score,
            passed,
        });
        if self.persisted.history.len() > 200 {
            let excess = self.persisted.history.len() - 200;
            self.persisted.history.drain(0..excess);
        }
        // La partida ya está terminada: se quita de partidas guardadas.
        if let Some(k) = saved_key {
            self.persisted.saved_games.retain(|g| g.key != k);
        }
        self.save_persisted();
        self.review_only_failed = false;
        self.scroll_top = true;
        self.screen = Screen::Result;
    }

    // -- screens ------------------------------------------------------------
    fn render_update_banner(&mut self, ui: &mut Ui) {
        let state = match self.update.lock() {
            Ok(g) => g.clone(),
            Err(_) => return,
        };
        let handle = self.update.clone();
        let set_state = move |s: UpdateState| {
            if let Ok(mut g) = handle.lock() {
                *g = s;
            }
        };
        match state {
            UpdateState::None => {}
            UpdateState::Checking => {
                ui.add_space(14.0);
                surface(c_soft(), 14, 16, Stroke::new(1.0, c_border())).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(stext("Buscando actualización…", 13.5, c_navy()));
                });
            }
            UpdateState::UpToDate { version } => {
                ui.add_space(14.0);
                surface(c_green_tint(), 14, 16, Stroke::new(1.0, c_green_line())).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(stext(format!("Ya tienes la última versión ({}).", version), 13.5, c_green()));
                        let bw = 80.0;
                        if paint_button(ui, bw, 34.0, "Cerrar", c_card(), c_text(), Some(c_border()), 10, 12.5, true).clicked() {
                            set_state(UpdateState::None);
                        }
                    });
                });
            }
            UpdateState::Error => {
                ui.add_space(14.0);
                surface(c_amber_bg(), 14, 16, Stroke::new(1.0, c_amber_line())).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(stext("No se pudo comprobar la actualización.", 13.5, c_amber()));
                    ui.add_space(2.0);
                    ui.label(rtext("Revisa la conexión a internet e inténtalo otra vez.", 12.5, c_text()));
                });
            }
            UpdateState::Downloading { version } => {
                ui.add_space(14.0);
                surface(c_soft(), 14, 16, Stroke::new(1.0, c_border())).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(stext(format!("Descargando la versión {}…", version), 13.5, c_navy()));
                    ui.add_space(2.0);
                    ui.label(rtext(
                        "La actualización se prepara sola en segundo plano.",
                        12.0,
                        c_muted(),
                    ));
                });
            }
            UpdateState::Ready { version, file, html_url } => {
                ui.add_space(14.0);
                surface(c_green_tint(), 14, 16, Stroke::new(1.0, c_green_line())).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(stext(format!("Nueva versión {} descargada", version), 14.0, c_green()));
                    ui.add_space(2.0);
                    ui.label(rtext(
                        "Pulsa «Reiniciar y actualizar» para instalar la nueva versión.",
                        12.5,
                        c_text(),
                    ));
                    ui.add_space(10.0);
                    let bw = ((ui.available_width() - 8.0) / 2.0).max(90.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if paint_button(ui, bw, 42.0, "Reiniciar y actualizar", c_green(), Color32::WHITE, None, 12, 13.5, true).clicked() {
                            if update::apply_update(&file, &html_url) {
                                std::process::exit(0);
                            }
                            set_state(UpdateState::Failed {
                                version: version.clone(),
                                html_url: html_url.clone(),
                            });
                        }
                        if paint_button(ui, bw, 42.0, "Más tarde", c_card(), c_text(), Some(c_border()), 12, 13.5, true).clicked() {
                            set_state(UpdateState::None);
                            self.update_snoozed = true;
                        }
                    });
                });
            }
            UpdateState::Available { version, url, html_url } => {
                ui.add_space(14.0);
                surface(c_green_tint(), 14, 16, Stroke::new(1.0, c_green_line())).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(stext(format!("Nueva versión {} disponible", version), 14.0, c_green()));
                    ui.add_space(2.0);
                    ui.label(rtext(
                        "Pulsa «Descargar» para abrir la descarga en el navegador.",
                        12.5,
                        c_text(),
                    ));
                    ui.add_space(10.0);
                    let bw = ((ui.available_width() - 8.0) / 2.0).max(90.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if paint_button(ui, bw, 42.0, "Descargar", c_green(), Color32::WHITE, None, 12, 13.5, true).clicked() {
                            update::open_url(if url.is_empty() { &html_url } else { &url });
                        }
                        if paint_button(ui, bw, 42.0, "Más tarde", c_card(), c_text(), Some(c_border()), 12, 13.5, true).clicked() {
                            set_state(UpdateState::None);
                        }
                    });
                });
            }
            UpdateState::Failed { version, html_url } => {
                ui.add_space(14.0);
                surface(c_amber_bg(), 14, 16, Stroke::new(1.0, c_amber_line())).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(stext(format!("Nueva versión {} disponible", version), 14.0, c_amber()));
                    ui.add_space(2.0);
                    ui.label(rtext(
                        "No se pudo descargar automáticamente. Puedes descargarla desde la página de GitHub.",
                        12.5,
                        c_text(),
                    ));
                    ui.add_space(10.0);
                    let bw = ((ui.available_width() - 8.0) / 2.0).max(90.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if paint_button(ui, bw, 42.0, "Abrir descarga", c_amber(), Color32::WHITE, None, 12, 13.5, true).clicked() {
                            update::open_url(&html_url);
                        }
                        if paint_button(ui, bw, 42.0, "Más tarde", c_card(), c_text(), Some(c_border()), 12, 13.5, true).clicked() {
                            set_state(UpdateState::None);
                        }
                    });
                });
            }
        }
    }

    /// Botón atrás de Android: vuelve a la pantalla anterior igual que "< Volver" / "< Salir".
    fn navigate_back(&mut self, ctx: &egui::Context) {
        match self.screen {
            Screen::Home => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Screen::Session => {
                if let Some(s) = self.session.as_mut() {
                    if s.confirm_finish {
                        s.confirm_finish = false;
                        return;
                    }
                }
                if self.screen == Screen::Session {
                    self.persist_current_session();
                }
                self.session = None;
                self.scroll_top = true;
                self.screen = Screen::Home;
            }
            Screen::Practice | Screen::History | Screen::Result | Screen::SavedGames => {
                self.scroll_top = true;
                self.screen = Screen::Home;
            }
        }
    }

    /// Botón para borrar a la vez los fallos, el historial, las preguntas guardadas y las partidas guardadas, con confirmación.
    fn render_reset_button(&mut self, ui: &mut Ui) {
        let failed_n = self.persisted.failed.len();
        let history_n = self.persisted.history.len();
        let saved_q_n = self.persisted.saved_questions.len();
        let saved_g_n = self.persisted.saved_games.len();
        if failed_n == 0 && history_n == 0 && saved_q_n == 0 && saved_g_n == 0 {
            return;
        }
        ui.add_space(12.0);
        if self.reset_confirm {
            surface(c_red_bg(), 14, 16, Stroke::new(1.0, c_red_line())).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(mtext(
                    format!(
                        "¿Borrar todo? Se borrarán {} fallos, {} tests del historial, {} preguntas guardadas y {} partidas guardadas. No se puede deshacer.",
                        failed_n, history_n, saved_q_n, saved_g_n
                    ),
                    13.0,
                    c_text(),
                ));
                ui.add_space(8.0);
                let bw = ((ui.available_width() - 8.0) / 2.0).max(90.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if paint_button(ui, bw, 42.0, "Sí, borrar todo", c_red(), Color32::WHITE, None, 12, 13.5, true).clicked() {
                        self.persisted.failed.clear();
                        self.persisted.history.clear();
                        self.persisted.saved_questions.clear();
                        self.persisted.saved_games.clear();
                        self.history_confirm_clear = false;
                        self.reset_confirm = false;
                        self.save_persisted();
                    }
                    if paint_button(ui, bw, 42.0, "Cancelar", c_card(), c_text(), Some(c_border()), 12, 13.5, true).clicked() {
                        self.reset_confirm = false;
                    }
                });
            });
        } else {
            let bw = ui.available_width().min(250.0);
            if paint_button(ui, bw, 40.0, "Resetear fallos e historial", c_card(), c_red(), Some(c_red_line()), 12, 13.0, true).clicked() {
                self.reset_confirm = true;
            }
        }
    }

    fn render_home(&mut self, ui: &mut Ui) {
        let w = ui.available_width();

        // Header: saludo + botón de tema + logo
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let btn_w = 40.0;
            let text_w = (w - 62.0 - btn_w - 20.0).max(120.0);
            ui.vertical(|ui| {
                ui.set_width(text_w);
                ui.add_space(4.0);
                ui.label(btext("Hola, futuro conductor.", 26.0, c_navy()));
                ui.add_space(8.0);
                let sub = match self.home_type {
                    ExamType::Mercancias => {
                        "Entrena para el CAP de mercancías (C / C+E) con el banco oficial, simulacros y tests por temario."
                    }
                    ExamType::Viajeros => {
                        "Entrena para el CAP de viajeros (D) con el banco oficial, simulacros y tests por temario."
                    }
                };
                ui.label(rtext(sub, 13.5, c_muted()));
            });
            if theme_toggle_button(ui).on_hover_text("Cambiar tema").clicked() {
                if let Some(t) = toggle_theme(ui.ctx()) {
                    self.persisted.theme = Some(t);
                    self.save_persisted();
                }
            }
            let (rect, _) = ui.allocate_exact_size(vec2(62.0, 62.0), Sense::hover());
            let logo = egui::Image::new((self.logo.id(), vec2(62.0, 62.0)))
                .corner_radius(CornerRadius::same(16));
            ui.put(rect, logo);
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            if paint_button(ui, 200.0, 36.0, "Buscar actualización", c_card(), c_text(), Some(c_border()), 10, 13.0, true).clicked() {
                update::check_now(ui.ctx().clone(), self.update.clone());
            }
            ui.label(rtext(format!("Versión {}", update::CURRENT_VERSION), 12.0, c_muted()));
        });
        self.render_update_banner(ui);
        ui.add_space(18.0);

        let mut sel_type = self.home_type;
        let mut sel_mod = self.home_modality;
        let mut sel_mixed = self.home_mixed;
        let mut immediate = self.persisted.immediate;
        let mut imm_changed = false;
        let mut start = false;
        let mut practice_go = false;
        let mut menu_click: Option<usize> = None;
        let failed_n = self.persisted.failed.len();
        let history_n = self.persisted.history.len();
        let saved_q_n = self.persisted.saved_questions.len();
        let saved_g_n = self.persisted.saved_games.len();

        let wide = w >= 860.0;
        if wide {
            let gap = 16.0;
            let left_w = ((w - gap) * 0.57).floor();
            let right_w = w - gap - left_w;
            // Alineación superior: la columna derecha empieza a la misma altura que la izquierda.
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
                ui.spacing_mut().item_spacing.x = gap;
                ui.allocate_ui_with_layout(
                    vec2(left_w, 10.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(left_w);
                        setup_card(ui, &mut sel_type, &mut sel_mod, &mut sel_mixed);
                    },
                );
                ui.allocate_ui_with_layout(
                    vec2(right_w, 10.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(right_w);
                        correction_card(ui, &mut immediate, &mut imm_changed);
                        ui.add_space(14.0);
                        start_block(ui, sel_type, sel_mod, &mut start);
                        ui.add_space(10.0);
                        if practice_block(ui) {
                            practice_go = true;
                        }
                        ui.add_space(16.0);
                        if let Some(i) = menu_card(ui, failed_n, saved_q_n, saved_g_n, history_n) {
                            menu_click = Some(i);
                        }
                        self.render_reset_button(ui);
                        footer_note(ui);
                    },
                );
            });
        } else {
            setup_card(ui, &mut sel_type, &mut sel_mod, &mut sel_mixed);
            ui.add_space(14.0);
            correction_card(ui, &mut immediate, &mut imm_changed);
            ui.add_space(14.0);
            start_block(ui, sel_type, sel_mod, &mut start);
            ui.add_space(10.0);
            if practice_block(ui) {
                practice_go = true;
            }
            ui.add_space(16.0);
            menu_click = menu_card(ui, failed_n, saved_q_n, saved_g_n, history_n);
            self.render_reset_button(ui);
            footer_note(ui);
        }

        self.home_type = sel_type;
        self.home_modality = sel_mod;
        self.home_mixed = sel_mixed;
        if imm_changed {
            self.persisted.immediate = immediate;
            self.save_persisted();
        }
        if start {
            self.start_exam(sel_type, sel_mod);
            return;
        }
        if practice_go {
            self.scroll_top = true;
            self.screen = Screen::Practice;
            return;
        }
        if let Some(i) = menu_click {
            self.scroll_top = true;
            match i {
                0 => self.start_review(),
                1 => self.start_saved_questions(),
                2 => self.screen = Screen::SavedGames,
                3 => self.screen = Screen::History,
                _ => {}
            }
        }
    }

    fn render_practice(&mut self, ui: &mut Ui) {
        if top_bar(ui, "Practicar por objetivos") {
            self.scroll_top = true;
            self.screen = Screen::Home;
            return;
        }
        ui.add_space(12.0);
        ui.label(btext("ELIGE UNA SECCIÓN O UN OBJETIVO", 11.5, c_muted()));
        ui.add_space(6.0);

        let mut sel = self.practice_sel.clone();
        let mut open = self.practice_open.clone();
        let bank = self.bank;
        let count_of = |key: &str| -> usize {
            bank.questions.iter().filter(|q| q.objective == key).count()
        };
        for (idx, s) in SECTIONS_ORDER.iter().enumerate() {
            if idx > 0 {
                ui.add_space(10.0);
            }
            let objs: Vec<_> = OBJECTIVES.iter().filter(|o| o.section == *s).collect();
            if objs.is_empty() {
                continue;
            }
            let sec_count: usize = objs.iter().map(|o| count_of(o.key)).sum();
            let js: Vec<_> = objs.iter().filter(|o| sel.contains(&o.key)).collect();
            let all_sel = js.len() == objs.len();
            let some_sel = !js.is_empty();
            let sel_q: usize = js.iter().map(|o| count_of(o.key)).sum();
            let is_open = open.contains(s);
            let stroke = if some_sel {
                Stroke::new(1.6, c_green_line())
            } else {
                Stroke::new(1.0, c_border())
            };
            surface(c_card(), 14, 18, stroke).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let mut toggle_sel = false;
                let mut toggle_open = false;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    if select_box(ui, some_sel).clicked() {
                        toggle_sel = true;
                    }
                    let tw = (ui.available_width() - 132.0).max(110.0);
                    ui.allocate_ui_with_layout(
                        vec2(tw, 10.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_width(tw);
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                chip(ui, section_chip(*s), c_amber_bg(), c_amber());
                                if ui
                                    .add(
                                        Label::new(btext(section_title(*s), 15.0, c_navy()))
                                            .sense(Sense::click()),
                                    )
                                    .clicked()
                                {
                                    toggle_open = true;
                                }
                            });
                            ui.add_space(2.0);
                            let sub = format!(
                                "{} · {} preguntas disponibles",
                                section_subtitle(*s),
                                fmt_int(sec_count)
                            );
                            if ui
                                .add(Label::new(rtext(sub, 12.0, c_muted())).sense(Sense::click()))
                                .clicked()
                            {
                                toggle_open = true;
                            }
                        },
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if chevron_button(ui, is_open).clicked() {
                            toggle_open = true;
                        }
                        if all_sel {
                            badge_pill(ui, &format!("{} sel.", fmt_int(sec_count)), c_green_bg(), c_green());
                        } else if some_sel {
                            badge_pill(ui, &format!("{} sel.", fmt_int(sel_q)), c_green_bg(), c_green());
                        } else {
                            badge_pill(ui, "Sin seleccionar", c_soft(), c_muted());
                        }
                    });
                });
                if is_open {
                    ui.add_space(6.0);
                    let wline = ui.available_width();
                    let (lr, _) = ui.allocate_exact_size(vec2(wline, 1.0), Sense::hover());
                    ui.painter().rect_filled(lr, CornerRadius::ZERO, c_border());
                    ui.add_space(4.0);
                    for o in &objs {
                        let cnt = count_of(o.key);
                        let osel = sel.contains(&o.key);
                        let mut row_clicked = false;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            if select_box(ui, osel).clicked() {
                                row_clicked = true;
                            }
                            let tw = ui.available_width().max(90.0);
                            ui.allocate_ui_with_layout(
                                vec2(tw, 10.0),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.set_width(tw);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        chip(ui, key_label(o.key), c_soft_2(), c_navy());
                                        let text = format!(
                                            "{} · {} disponibles",
                                            o.title,
                                            fmt_int(cnt)
                                        );
                                        if ui
                                            .add(
                                                Label::new(rtext(
                                                    text,
                                                    13.0,
                                                    if osel { c_green() } else { c_navy() },
                                                ))
                                                .sense(Sense::click()),
                                            )
                                            .clicked()
                                        {
                                            row_clicked = true;
                                        }
                                    });
                                },
                            );
                        });
                        if row_clicked {
                            if osel {
                                sel.retain(|k| *k != o.key);
                            } else {
                                sel.push(o.key);
                            }
                        }
                        ui.add_space(4.0);
                    }
                }
                if toggle_sel {
                    if all_sel {
                        for o in &objs {
                            sel.retain(|k| *k != o.key);
                        }
                    } else {
                        for o in &objs {
                            if !sel.contains(&o.key) {
                                sel.push(o.key);
                            }
                        }
                    }
                }
                if toggle_open {
                    if is_open {
                        open.retain(|x| *x != *s);
                    } else {
                        open.push(*s);
                    }
                }
            });
        }
        self.practice_sel = sel;
        self.practice_open = open;

        ui.add_space(16.0);
        let mut start = false;
        surface(c_card(), 18, 20, Stroke::new(1.0, c_border())).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(stext("Cómo corregir", 14.5, c_navy()));
            ui.add_space(6.0);
            if correction_selector(ui, &mut self.persisted.immediate) {
                self.save_persisted();
            }
            ui.add_space(14.0);
            ui.label(stext("Número de preguntas", 14.5, c_navy()));
            ui.add_space(6.0);
            let w = ui.available_width();
            let gap = 8.0;
            let bw = ((w - gap * 3.0) / 4.0).max(56.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for c in [CountChoice::TwentyFive, CountChoice::Fifty, CountChoice::Hundred, CountChoice::All] {
                    let selc = self.practice_count == c;
                    if paint_button(
                        ui,
                        bw,
                        42.0,
                        c.label(),
                        if selc { c_green() } else { c_soft() },
                        if selc { Color32::WHITE } else { c_text() },
                        if selc { None } else { Some(c_border()) },
                        12,
                        14.0,
                        true,
                    )
                    .clicked()
                    {
                        self.practice_count = c;
                    }
                }
            });
            ui.add_space(14.0);
            let pool_len = self.practice_pool().len();
            if pool_len == 0 {
                ui.label(rtext(
                    "Ningún objetivo seleccionado. Marca una sección o un objetivo arriba.",
                    12.5,
                    c_muted(),
                ));
            } else {
                let n = self.practice_count.amount(pool_len).min(pool_len);
                ui.label(stext(format!("Seleccionado: {}", self.practice_title()), 13.0, c_navy()));
                ui.add_space(2.0);
                ui.label(rtext(
                    format!("{} preguntas disponibles · harás {} preguntas", fmt_int(pool_len), fmt_int(n)),
                    12.5,
                    c_muted(),
                ));
            }
            ui.add_space(12.0);
            let n = if pool_len == 0 {
                0
            } else {
                self.practice_count.amount(pool_len).min(pool_len)
            };
            let label = if pool_len == 0 {
                "Elige sección u objetivo".to_string()
            } else {
                format!("Comenzar práctica ({} preguntas)", n)
            };
            if paint_button(
                ui,
                ui.available_width(),
                50.0,
                &label,
                c_green(),
                Color32::WHITE,
                None,
                14,
                15.5,
                pool_len > 0,
            )
            .clicked()
            {
                start = true;
            }
        });
        if start {
            self.start_practice();
            return;
        }
    }

    fn render_session(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        if self.scroll_top {
            ui.scroll_to_rect(
                Rect::from_min_size(ui.cursor().min, vec2(1.0, 1.0)),
                Some(egui::Align::TOP),
            );
            self.scroll_top = false;
        }
        let bank = self.bank;
        let mut action = SessionAction::None;
        let Some(sess) = self.session.as_mut() else {
            self.screen = Screen::Home;
            return;
        };
        let total = sess.qids.len();
        if total == 0 {
            self.session = None;
            self.screen = Screen::Home;
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(500));
        let cur = sess.cur.min(total - 1);
        // Auto-avance en corrección inmediata: 0,5 s si es correcta y 1,5 s si es incorrecta.
        let mut auto_next = false;
        if let Some(t) = sess.advance_at {
            let now = Instant::now();
            if now >= t {
                sess.advance_at = None;
                auto_next = true;
            } else {
                ctx.request_repaint_after(t - now);
            }
        }
        let mut answer_record: Option<(u32, bool)> = None;
        let mut dirty = false;
        let saved_cods: Vec<u32> = self.persisted.saved_questions.clone();
        let w = ui.available_width();
        let letter = ["A", "B", "C", "D"];
        let elapsed = sess.started.elapsed().as_secs();
        let has_limit = sess.time_limit_secs > 0;
        let remaining = sess.time_limit_secs.saturating_sub(elapsed);
        let time_up = has_limit && remaining == 0;
        let answered_count = sess.answers.iter().filter(|a| a.is_some()).count();
        let q_cod = bank.questions[sess.qids[cur]].cod;
        let mut new_theme: Option<String> = None;
        let mut toggle_saved = false;

        // Barra superior: cerrar, número de pregunta y estado, y botones de tema, guardar y mapa.
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if close_button(ui).on_hover_text("Salir del test").clicked() {
                action = SessionAction::Exit;
            }
            let right_w = 40.0 * 3.0 + 6.0 * 2.0 + 4.0;
            let info_w = (w - 40.0 - right_w - 8.0).max(60.0);
            ui.allocate_ui_with_layout(
                vec2(info_w, 48.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 2.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.label(btext(format!("{} / {}", cur + 1, total), 20.0, c_navy()));
                        if sess.immediate {
                            chip(ui, "INMEDIATA", c_green_bg(), c_green());
                        } else {
                            chip(ui, "EXAMEN", c_amber_bg(), c_amber());
                        }
                        if cur >= sess.scoring {
                            chip(ui, "RESERVA", c_amber_bg(), c_amber());
                        }
                    });
                    let (txt, col) = if has_limit {
                        (
                            fmt_clock(remaining),
                            if remaining < 60 { c_red() } else { c_muted() },
                        )
                    } else {
                        (fmt_clock(elapsed), c_muted())
                    };
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        let (cr, _) = ui.allocate_exact_size(vec2(14.0, 16.0), Sense::hover());
                        let p = ui.painter_at(cr);
                        let c = cr.center();
                        p.circle_stroke(c, 6.0, Stroke::new(1.4, col));
                        p.line_segment([c, pos2(c.x, c.y - 3.2)], Stroke::new(1.4, col));
                        p.line_segment([c, pos2(c.x + 2.6, c.y + 1.4)], Stroke::new(1.4, col));
                        ui.label(rtext(
                            format!("{} · {} resp.", txt, answered_count),
                            13.0,
                            col,
                        ));
                    });
                },
            );
            if theme_toggle_button(ui).on_hover_text("Cambiar tema").clicked() {
                new_theme = toggle_theme(ctx);
            }
            if bookmark_button(ui, saved_cods.contains(&q_cod)).clicked() {
                toggle_saved = true;
            }
            let map_open = sess.show_map;
            if map_button(ui, map_open).clicked() {
                sess.show_map = !sess.show_map;
            }
        });

        // Barra de progreso fina.
        ui.add_space(6.0);
        let (bar_rect, _) = ui.allocate_exact_size(vec2(w, 5.0), Sense::hover());
        {
            let p = ui.painter_at(bar_rect);
            p.rect_filled(bar_rect, CornerRadius::same(3), c_soft_2());
            let frac = (cur as f32 + 1.0) / total as f32;
            if frac > 0.0 {
                let fr = Rect::from_min_size(bar_rect.min, vec2(bar_rect.width() * frac, bar_rect.height()));
                p.rect_filled(fr, CornerRadius::same(3), if cur >= sess.scoring { Color32::from_rgb(230, 160, 40) } else { c_green() });
            }
        }

        if time_up {
            ui.add_space(10.0);
            surface(c_amber_bg(), 12, 14, Stroke::new(1.0, c_amber_line())).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(mtext("Se ha agotado el tiempo. El examen se corrige ahora.", 13.0, c_amber()));
            });
        }

        // Tarjeta de la pregunta.
        ui.add_space(14.0);
        let q = &bank.questions[sess.qids[cur]];
        let answered_opt = sess.answers[cur];
        let revealed = sess.immediate && answered_opt.is_some();
        let q_title = objective_title(q.objective);

        surface(c_card(), 20, 22, Stroke::new(1.0, c_border())).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                chip(ui, &format!("COD: {}", q.cod), c_soft_2(), c_navy());
                if !q.objective.is_empty() {
                    let ow = (ui.available_width() - 2.0).max(40.0);
                    ui.allocate_ui_with_layout(
                        vec2(ow, 24.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.add(
                                egui::Label::new(rtext(
                                    format!("{} · {}", key_label(q.objective), q_title),
                                    13.5,
                                    c_muted(),
                                ))
                                .truncate(),
                            );
                        },
                    );
                }
            });
            ui.add_space(12.0);
            ui.label(stext(&q.text, 20.0, c_navy()));
        });

        // Opciones: una tarjeta por opción. También se responde con A, B, C o D.
        let key_choice: Option<usize> = if !revealed && !time_up {
            ctx.input(|i| {
                if i.key_pressed(egui::Key::A) {
                    Some(0)
                } else if i.key_pressed(egui::Key::B) {
                    Some(1)
                } else if i.key_pressed(egui::Key::C) {
                    Some(2)
                } else if i.key_pressed(egui::Key::D) {
                    Some(3)
                } else {
                    None
                }
            })
        } else {
            None
        };
        ui.add_space(12.0);
        for i in 0..4 {
            let style = if revealed {
                if i as u8 == q.answer {
                    OptStyle::Correct
                } else if Some(i as u8) == answered_opt {
                    OptStyle::Wrong
                } else {
                    OptStyle::Dim
                }
            } else if Some(i as u8) == answered_opt {
                OptStyle::Selected
            } else {
                OptStyle::Normal
            };
            let resp = option_row(ui, letter[i], &q.options[i], style, !revealed && !time_up);
            if resp.clicked() || key_choice == Some(i) {
                sess.answers[cur] = Some(i as u8);
                if sess.immediate {
                    let ms = if i as u8 == q.answer {
                        AUTO_NEXT_RIGHT_MS
                    } else {
                        AUTO_NEXT_WRONG_MS
                    };
                    sess.advance_at = Some(Instant::now() + Duration::from_millis(ms));
                    ctx.request_repaint_after(Duration::from_millis(ms));
                }
                answer_record = Some((q.cod, i as u8 == q.answer));
                dirty = true;
            }
            ui.add_space(12.0);
        }

        if revealed {
            let correct = answered_opt == Some(q.answer);
            let (exp_fill, exp_stroke, title_col) = if correct {
                (c_green_tint(), c_green_line(), c_green())
            } else {
                (c_red_bg(), c_red_line(), c_red())
            };
            surface(exp_fill, 16, 16, Stroke::new(1.0, exp_stroke)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(btext(
                    if correct { "Respuesta correcta" } else { "Respuesta incorrecta" },
                    14.5,
                    title_col,
                ));
                ui.add_space(4.0);
                ui.label(rtext(
                    format!(
                        "Respuesta correcta: {} - {}",
                        letter[q.answer as usize], q.options[q.answer as usize]
                    ),
                    13.5,
                    c_text(),
                ));
                if let Some(a) = answered_opt {
                    if a != q.answer {
                        ui.add_space(2.0);
                        ui.label(rtext(
                            format!(
                                "Tu respuesta: {} - {}",
                                letter[a as usize], q.options[a as usize]
                            ),
                            13.5,
                            c_red(),
                        ));
                    }
                }
                if !q.norma.is_empty() {
                    ui.add_space(6.0);
                    ui.label(rtext(format!("Norma: {}", q.norma), 12.5, c_muted()));
                }
                if !q.referencia.is_empty()
                    && q.referencia != "Sin referencias doctrinales"
                    && q.referencia != q.norma
                {
                    ui.label(rtext(format!("Referencia doctrinal: {}", q.referencia), 12.5, c_muted()));
                }
            });
            ui.add_space(12.0);
        }

        // Pie: Anterior · Finalizar · Siguiente (como en la foto).
        let gap = 10.0;
        let prev_w = (w * 0.24).max(92.0);
        let next_w = (w * 0.34).max(120.0);
        let fin_w = (w - prev_w - next_w - gap * 2.0).max(90.0);
        let is_last = cur + 1 >= total;
        let prev_enabled = cur > 0 && !time_up;
        let mut finish_confirm = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            if footer_button(ui, prev_w, 56.0, "Anterior", FooterKind::Prev, prev_enabled).clicked()
                && prev_enabled
            {
                action = SessionAction::Goto(cur - 1);
            }
            if footer_button(ui, fin_w, 56.0, "Finalizar", FooterKind::Finish, !time_up).clicked()
                && !time_up
            {
                finish_confirm = true;
            }
            let next_label = if is_last || time_up {
                "Ver resultados"
            } else {
                "Siguiente"
            };
            if footer_button(ui, next_w, 56.0, next_label, FooterKind::Next, !time_up).clicked()
                && !time_up
            {
                if is_last {
                    action = SessionAction::Finish;
                } else {
                    action = SessionAction::Goto(cur + 1);
                }
            }
        });
        if finish_confirm {
            if sess.answers.iter().all(|a| a.is_some()) {
                action = SessionAction::Finish;
            } else {
                sess.confirm_finish = true;
            }
        }

        // Aviso de auto-avance en corrección inmediata.
        if sess.immediate {
            if let Some(t) = sess.advance_at {
                let left_ms = t.saturating_duration_since(Instant::now()).as_millis() as u64;
                let s = format!("{:.1}", left_ms as f32 / 1000.0).replace('.', ",");
                let msg = if sess.answers[cur] == Some(q.answer) {
                    if is_last {
                        format!("Respuesta correcta. Resultados en {} s…", s)
                    } else {
                        format!("Respuesta correcta. Siguiente pregunta en {} s…", s)
                    }
                } else if is_last {
                    format!("Respuesta incorrecta. Resultados en {} s…", s)
                } else {
                    format!("Respuesta incorrecta. Siguiente pregunta en {} s…", s)
                };
                ui.add_space(8.0);
                ui.label(rtext(msg, 12.5, c_muted()));
            } else if sess.answers[cur].is_none() && !time_up {
                ui.add_space(8.0);
                ui.label(rtext(
                    "Selecciona una respuesta o pulsa «Siguiente» para saltar la pregunta.",
                    12.5,
                    c_muted(),
                ));
            }
        }

        // Confirmación antes de finalizar si quedan preguntas sin responder.
        if sess.confirm_finish && !time_up {
            let unanswered = sess.answers.iter().filter(|a| a.is_none()).count();
            ui.add_space(12.0);
            surface(c_amber_bg(), 16, 16, Stroke::new(1.0, c_amber_line())).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(mtext(
                    format!(
                        "¿Finalizar ya? Quedan {} preguntas sin contestar. Las no contestadas no puntúan.",
                        unanswered
                    ),
                    13.0,
                    c_text(),
                ));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    if paint_button(ui, 150.0, 42.0, "Sí, finalizar", c_green(), Color32::WHITE, None, 12, 14.0, true).clicked() {
                        action = SessionAction::Finish;
                    }
                    if paint_button(ui, 110.0, 42.0, "Cancelar", c_card(), c_text(), Some(c_border()), 12, 14.0, true).clicked() {
                        sess.confirm_finish = false;
                    }
                });
            });
        }

        // Mapa de preguntas: en corrección normal siempre visible al final.
        if !sess.immediate {
            ui.add_space(14.0);
            if let Some(i) = question_map(ui, sess, bank, &saved_cods) {
                action = SessionAction::Goto(i);
            }
        }

        // Mapa de preguntas en corrección inmediata (se abre con el botón «Mapa»).
        if sess.immediate && sess.show_map {
            ui.add_space(14.0);
            if let Some(i) = question_map(ui, sess, bank, &saved_cods) {
                action = SessionAction::Goto(i);
            }
        }

        if time_up {
            action = SessionAction::Finish;
        } else if auto_next && matches!(action, SessionAction::None) {
            if cur + 1 >= total {
                action = SessionAction::Finish;
            } else {
                action = SessionAction::Goto(cur + 1);
            }
        }

        if let Some(t) = new_theme {
            self.persisted.theme = Some(t);
            self.save_persisted();
        }

        let action_goto = matches!(action, SessionAction::Goto(_));
        let action_ends = matches!(action, SessionAction::Finish | SessionAction::Exit);
        if toggle_saved {
            if let Some(pos) = self.persisted.saved_questions.iter().position(|c| *c == q_cod) {
                self.persisted.saved_questions.remove(pos);
            } else {
                self.persisted.saved_questions.push(q_cod);
            }
            self.save_persisted();
        }
        match action {
            SessionAction::Exit => {
                // Guarda la partida antes de salir para poder continuarla después.
                self.persist_current_session();
                self.session = None;
                self.scroll_top = true;
                self.screen = Screen::Home;
            }
            SessionAction::Goto(i) => {
                if let Some(s) = self.session.as_mut() {
                    s.cur = i.min(s.qids.len().saturating_sub(1));
                    s.confirm_finish = false;
                    s.advance_at = None;
                }
                self.scroll_top = true;
            }
            SessionAction::Finish => {
                self.finish_session();
            }
            SessionAction::None => {}
        }
        if !action_ends && self.session.is_some() && (dirty || action_goto) {
            self.persist_current_session();
        }

        // En corrección inmediata se guarda el fallo o el acierto al responder,
        // aunque el test no llegue a finalizarse.
        if let Some((cod, correct)) = answer_record {
            let changed = if correct {
                let before = self.persisted.failed.len();
                self.persisted.failed.retain(|c| *c != cod);
                self.persisted.failed.len() != before
            } else if !self.persisted.failed.contains(&cod) {
                self.persisted.failed.push(cod);
                true
            } else {
                false
            };
            if changed {
                self.save_persisted();
            }
        }
    }

    fn render_result(&mut self, ui: &mut Ui) {
        let bank = self.bank;
        if self.scroll_top {
            ui.scroll_to_rect(
                Rect::from_min_size(ui.cursor().min, vec2(1.0, 1.0)),
                Some(egui::Align::TOP),
            );
            self.scroll_top = false;
        }
        let Some(sess) = self.session.as_mut() else {
            self.screen = Screen::Home;
            return;
        };
        let total = sess.qids.len();
        let scoring = sess.scoring;
        let letter = ["A", "B", "C", "D"];
        let mut correct = 0usize;
        let mut wrong = 0usize;
        let mut blank = 0usize;
        for i in 0..scoring.min(total) {
            let q = &bank.questions[sess.qids[i]];
            match sess.answers[i] {
                Some(a) if a == q.answer => correct += 1,
                Some(_) => wrong += 1,
                None => blank += 1,
            }
        }
        let score = correct as f32 - 0.5 * wrong as f32;
        let min_score = scoring as f32 * 0.5;
        let passed = score >= min_score;
        let exam_cfg = match sess.kind {
            SessionKind::Exam(t, m) => Some((t, m)),
            _ => None,
        };
        let w = ui.available_width();
        let mut go_home = false;
        let mut retry: Option<(ExamType, Modality)> = None;
        let mut go_practice = false;

        // Score card
        surface(c_card(), 20, 22, Stroke::new(1.0, c_border())).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(stext(sess.title.clone(), 13.0, c_muted()));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 4.0);
                ui.label(btext(fmt_score(score), 40.0, c_navy()));
                ui.label(rtext(format!("/ {} puntos", scoring), 14.0, c_muted()));
                ui.add_space(8.0);
                status_badge(ui, passed);
            });
            ui.add_space(2.0);
            ui.label(rtext(
                format!("Mínimo para aprobar: {} puntos", fmt_score(min_score)),
                12.5,
                c_muted(),
            ));
            if let Some((t, _m)) = exam_cfg {
                let mut c_ok = 0usize;
                let mut c_tot = 0usize;
                let mut s_ok = 0usize;
                let mut s_tot = 0usize;
                for i in 0..scoring.min(total) {
                    let q = &bank.questions[sess.qids[i]];
                    let ok = sess.answers[i] == Some(q.answer);
                    if q.section == Section::S1 {
                        c_tot += 1;
                        if ok {
                            c_ok += 1;
                        }
                    } else {
                        s_tot += 1;
                        if ok {
                            s_ok += 1;
                        }
                    }
                }
                ui.add_space(2.0);
                let parts = if c_tot > 0 {
                    format!(
                        "Parte común: {}/{} aciertos · Especialidad ({}): {}/{} aciertos",
                        c_ok, c_tot, t.label(), s_ok, s_tot
                    )
                } else {
                    format!("Especialidad ({}): {}/{} aciertos", t.label(), s_ok, s_tot)
                };
                ui.label(stext(parts, 12.5, c_navy()));
            }
            if sess.kind == SessionKind::Review && self.persisted.failed.is_empty() {
                ui.add_space(4.0);
                ui.label(stext("¡Has corregido todos tus fallos! La lista de fallos está vacía.", 13.0, c_green()));
            }
            ui.add_space(16.0);
            let stats: Vec<(&str, String, Color32)> = vec![
                ("Aciertos (+1)", format!("{}", correct), c_green()),
                ("Errores (-0,5)", format!("{}", wrong), c_red()),
                ("En blanco (0)", format!("{}", blank), c_muted()),
                ("Preguntas", format!("{}", scoring), c_navy()),
                ("Tiempo", fmt_time(sess.elapsed_secs), c_navy()),
            ];
            stat_grid(ui, &stats);
        });

        ui.add_space(14.0);
        if paint_button(
            ui,
            w,
            48.0,
            if sess.review_all { "Ocultar revisión" } else { "Revisar respuestas" },
            c_card(),
            c_navy(),
            Some(c_border()),
            14,
            14.5,
            true,
        )
        .clicked()
        {
            sess.review_all = !sess.review_all;
        }
        ui.add_space(10.0);
        let bsp = 10.0;
        let bw = ((w - bsp) / 2.0).max(84.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = bsp;
            if let Some((t, m)) = exam_cfg {
                if paint_button(ui, bw, 50.0, "Repetir simulacro", c_green(), Color32::WHITE, None, 14, 14.5, true).clicked() {
                    retry = Some((t, m));
                }
            } else if paint_button(ui, bw, 50.0, "Practicar otro tema", c_green(), Color32::WHITE, None, 14, 14.5, true).clicked() {
                go_practice = true;
            }
            if paint_button(ui, bw, 50.0, "Volver al inicio", c_card(), c_text(), Some(c_border()), 14, 14.5, true).clicked() {
                go_home = true;
            }
        });

        if sess.review_all {
            ui.add_space(14.0);
            let mut only_failed = self.review_only_failed;
            ui.checkbox(
                &mut only_failed,
                rtext("Mostrar solo las falladas y en blanco", 13.0, c_text()),
            );
            self.review_only_failed = only_failed;
            ui.add_space(8.0);
            for i in 0..total {
                let q = &bank.questions[sess.qids[i]];
                let a = sess.answers[i];
                let ok = a == Some(q.answer);
                if self.review_only_failed && ok {
                    continue;
                }
                let bcol = if ok {
                    c_green_line()
                } else if a.is_none() {
                    c_border()
                } else {
                    c_red_line()
                };
                surface(c_card(), 16, 16, Stroke::new(1.0, bcol)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                        chip(ui, &format!("{}", i + 1), c_soft_2(), c_muted());
                        if i >= scoring {
                            chip(ui, "Reserva", c_amber_bg(), c_amber());
                        }
                        if ok {
                            chip(ui, "Correcta", c_green_bg(), c_green());
                        } else if a.is_none() {
                            chip(ui, "En blanco", c_amber_bg(), c_amber());
                        } else {
                            chip(ui, "Fallada", c_red_bg(), c_red());
                        }
                    });
                    ui.add_space(6.0);
                    ui.label(mtext(&q.text, 15.0, c_navy()));
                    ui.add_space(6.0);
                    for (idx, opt) in q.options.iter().enumerate() {
                        let is_ans = idx as u8 == q.answer;
                        let is_mine = Some(idx as u8) == a;
                        let (col, txt) = if is_ans {
                            (c_green(), format!("{} - {}  (correcta)", letter[idx], opt))
                        } else if is_mine {
                            (c_red(), format!("{} - {}  (tu respuesta)", letter[idx], opt))
                        } else {
                            (c_muted(), format!("{} - {}", letter[idx], opt))
                        };
                        ui.label(if is_ans { mtext(txt, 12.5, col) } else { rtext(txt, 12.5, col) });
                    }
                    if a.is_none() {
                        ui.add_space(4.0);
                        ui.label(rtext(
                            format!(
                                "Sin contestar · Respuesta correcta: {}",
                                letter[q.answer as usize]
                            ),
                            12.5,
                            c_amber(),
                        ));
                    }
                    if !q.norma.is_empty() {
                        ui.add_space(6.0);
                        ui.label(rtext(format!("Norma: {}", q.norma), 12.0, c_muted()));
                    }
                    if !q.referencia.is_empty()
                        && q.referencia != "Sin referencias doctrinales"
                        && q.referencia != q.norma
                    {
                        ui.label(rtext(format!("Referencia doctrinal: {}", q.referencia), 12.0, c_muted()));
                    }
                });
                ui.add_space(8.0);
            }
        }

        if let Some((t, m)) = retry {
            self.start_exam(t, m);
        } else if go_practice {
            self.scroll_top = true;
            self.screen = Screen::Practice;
        } else if go_home {
            self.scroll_top = true;
            self.screen = Screen::Home;
        }
    }

    fn render_saved_games(&mut self, ui: &mut Ui) {
        if top_bar(ui, "Partidas guardadas") {
            self.scroll_top = true;
            self.screen = Screen::Home;
            return;
        }
        ui.add_space(12.0);
        if self.persisted.saved_games.is_empty() {
            surface(c_card(), 20, 20, Stroke::new(1.0, c_border())).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(btext("No hay partidas guardadas", 17.0, c_navy()));
                ui.add_space(6.0);
                ui.label(rtext(
                    "Cuando empieces un simulacro, una práctica o un repaso, se guarda solo. Si sales antes de terminar, puedes continuarlo desde aquí.",
                    13.0,
                    c_muted(),
                ));
            });
            return;
        }
        ui.label(rtext(
            format!(
                "{} partidas guardadas en este dispositivo. Se guardan solas mientras haces el test.",
                self.persisted.saved_games.len()
            ),
            12.5,
            c_muted(),
        ));
        ui.add_space(8.0);
        let entries: Vec<SavedGame> = self.persisted.saved_games.clone();
        let mut resume: Option<i64> = None;
        let mut delete: Option<i64> = None;
        for g in &entries {
            let total = g.qids.len();
            let answered = g.answers.iter().filter(|a| a.is_some()).count();
            surface(c_card(), 16, 16, Stroke::new(1.0, c_border())).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(stext(&g.title, 14.0, c_navy()));
                ui.add_space(2.0);
                ui.label(rtext(
                    format!(
                        "{} de {} contestadas · guardada el {} · pregunta {}",
                        answered,
                        total,
                        fmt_date(g.ts),
                        (g.cur + 1).min(total.max(1))
                    ),
                    12.0,
                    c_muted(),
                ));
                if g.time_limit_secs > 0 {
                    let left = g.time_limit_secs.saturating_sub(g.elapsed_secs);
                    ui.label(rtext(
                        format!("Tiempo restante: {}", fmt_time(left)),
                        12.0,
                        c_muted(),
                    ));
                }
                ui.add_space(8.0);
                let bw = ((ui.available_width() - 8.0) / 2.0).max(90.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if paint_button(ui, bw, 42.0, "Continuar", c_green(), Color32::WHITE, None, 12, 13.5, true).clicked() {
                        resume = Some(g.key);
                    }
                    if paint_button(ui, bw, 42.0, "Borrar", c_card(), c_red(), Some(c_red_line()), 12, 13.5, true).clicked() {
                        delete = Some(g.key);
                    }
                });
            });
            ui.add_space(10.0);
        }
        if let Some(k) = delete {
            self.persisted.saved_games.retain(|g| g.key != k);
            self.save_persisted();
        }
        if let Some(k) = resume {
            self.resume_game(k);
        }
    }

    fn render_history(&mut self, ui: &mut Ui) {
        if top_bar(ui, "Historial") {
            self.scroll_top = true;
            self.screen = Screen::Home;
            return;
        }
        ui.add_space(12.0);
        if self.persisted.history.is_empty() {
            surface(c_card(), 20, 20, Stroke::new(1.0, c_border())).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(btext("Aún no hay tests guardados", 17.0, c_navy()));
                ui.add_space(6.0);
                ui.label(rtext(
                    "Cuando termines un simulacro, una práctica o un repaso, verás aquí tu resultado. El historial se guarda solo en este dispositivo.",
                    13.0,
                    c_muted(),
                ));
            });
            self.render_reset_button(ui);
            return;
        }
        let m = self.persisted.history.len();
        let mut clear_now = false;
        ui.label(rtext(format!("{} tests guardados en este dispositivo", m), 12.5, c_muted()));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if self.history_confirm_clear {
                if paint_button(ui, 190.0, 40.0, "Sí, borrar historial", c_red(), Color32::WHITE, None, 12, 13.0, true).clicked() {
                    clear_now = true;
                }
                if paint_button(ui, 100.0, 40.0, "Cancelar", c_card(), c_text(), Some(c_border()), 12, 13.0, true).clicked() {
                    self.history_confirm_clear = false;
                }
            } else if paint_button(
                ui,
                160.0,
                40.0,
                "Borrar historial",
                c_card(),
                c_red(),
                Some(c_red_line()),
                12,
                13.0,
                true,
            )
            .clicked()
            {
                self.history_confirm_clear = true;
            }
        });
        if clear_now {
            self.persisted.history.clear();
            self.history_confirm_clear = false;
            self.save_persisted();
            return;
        }
        self.render_reset_button(ui);
        ui.add_space(12.0);
        let entries: Vec<HistoryEntry> = self.persisted.history.iter().rev().cloned().collect();
        for e in &entries {
            history_row(ui, e);
            ui.add_space(8.0);
        }
    }
}

/// Mapa de las preguntas: verde = contestada, ámbar = guardada para repasar,
/// gris = sin contestar. Devuelve el índice pulsado.
fn question_map(ui: &mut Ui, sess: &Session, bank: &Bank, saved_cods: &[u32]) -> Option<usize> {
    let total = sess.qids.len();
    if total == 0 {
        return None;
    }
    let cur = sess.cur.min(total - 1);
    let mut goto = None;
    surface(c_card(), 14, 18, Stroke::new(1.0, c_border())).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(rtext("Mapa de las preguntas", 12.0, c_muted()));
        ui.add_space(2.0);
        ui.label(rtext(
            "Verde: contestada · rojo: fallada · borde ámbar: guardada para repasar · gris: sin contestar",
            11.0,
            c_muted(),
        ));
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for i in 0..total {
                let (rect, r) = ui.allocate_exact_size(vec2(30.0, 28.0), Sense::click());
                let p = ui.painter_at(rect);
                let saved = bank
                    .questions
                    .get(sess.qids[i])
                    .map_or(false, |q| saved_cods.contains(&q.cod));
                let ans = sess.answers.get(i).copied().flatten();
                // En corrección inmediata ya se sabe si la respuesta es correcta o fallada.
                let wrong = sess.immediate
                    && ans.is_some_and(|a| {
                        bank.questions
                            .get(sess.qids[i])
                            .is_some_and(|q| a != q.answer)
                    });
                let (fill, tc, st) = if wrong && i == cur {
                    (c_red(), Color32::WHITE, Stroke::NONE)
                } else if i == cur {
                    (c_green(), Color32::WHITE, Stroke::NONE)
                } else if wrong {
                    (c_red_bg(), c_red(), Stroke::NONE)
                } else if ans.is_some() {
                    (c_green_bg(), c_green(), Stroke::NONE)
                } else {
                    (c_soft(), c_muted(), Stroke::new(1.0, c_border()))
                };
                p.rect(rect, CornerRadius::same(8), fill, st, StrokeKind::Inside);
                if saved && i != cur {
                    p.rect_stroke(
                        rect,
                        CornerRadius::same(8),
                        Stroke::new(2.0, c_amber()),
                        StrokeKind::Inside,
                    );
                }
                p.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    format!("{}", i + 1),
                    f_semi(11.0),
                    tc,
                );
                if r.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if r.clicked() {
                    goto = Some(i);
                }
            }
        });
    });
    goto
}

enum SessionAction {
    None,
    Exit,
    Goto(usize),
    Finish,
}

impl eframe::App for CapApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Botón atrás del móvil en Android (egui-winit lo entrega como Escape).
        #[cfg(target_os = "android")]
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.navigate_back(ctx);
        }
        // Si el usuario no ha elegido tema, se usa el tema del sistema (y se actualiza si cambia).
        if self.persisted.theme.is_none() {
            if let Some(sys) = ctx.system_theme() {
                let sys_dark = sys == egui::Theme::Dark;
                if sys_dark != dark() {
                    set_dark_theme(sys_dark);
                    setup_style(ctx);
                }
            }
        }
        // Auto-actualización: si ya hay una versión nueva descargada y la app está en el inicio,
        // se instala sola y se reinicia.
        if !self.update_snoozed && self.session.is_none() && self.screen == Screen::Home {
            let ready = self.update.lock().ok().and_then(|g| match &*g {
                UpdateState::Ready { file, html_url, .. } => Some((file.clone(), html_url.clone())),
                _ => None,
            });
            if let Some((file, html_url)) = ready {
                if update::apply_update(&file, &html_url) {
                    std::process::exit(0);
                }
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame {
                fill: c_bg(),
                inner_margin: Margin::ZERO,
                ..Default::default()
            })
            .show(ctx, |ui| {
                ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    let outer = ui.available_width();
                    let max_w = match self.screen {
                        Screen::Home => 1320.0,
                        Screen::Session | Screen::Result => 940.0,
                        Screen::Practice | Screen::History | Screen::SavedGames => 900.0,
                    };
                    let w = outer.min(max_w);
                    let min_pad = if outer > 700.0 { 28.0 } else { 12.0 };
                    let pad = ((outer - w) * 0.5).max(min_pad);
                    let inner_w = (outer - pad * 2.0).max(200.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.add_space(pad);
                        ui.vertical(|ui| {
                            ui.set_width(inner_w);
                            ui.add_space(24.0);
                            if self.scroll_top {
                                ui.scroll_to_rect(
                                    Rect::from_min_size(ui.cursor().min, vec2(1.0, 1.0)),
                                    Some(egui::Align::TOP),
                                );
                                self.scroll_top = false;
                            }
                            match self.screen {
                                Screen::Home => self.render_home(ui),
                                Screen::Practice => self.render_practice(ui),
                                Screen::Session => self.render_session(ui, ctx),
                                Screen::Result => self.render_result(ui),
                                Screen::History => self.render_history(ui),
                                Screen::SavedGames => self.render_saved_games(ui),
                            }
                            ui.add_space(28.0);
                        });
                    });
                });
            });
    }
}

// ---------------------------------------------------------------------------
// Styling
// ---------------------------------------------------------------------------
fn setup_style(ctx: &egui::Context) {
    let mut visuals = if dark() { egui::Visuals::dark() } else { egui::Visuals::light() };
    visuals.panel_fill = c_bg();
    visuals.window_fill = c_bg();
    visuals.extreme_bg_color = c_card();
    visuals.override_text_color = Some(c_text());
    visuals.selection.bg_fill = c_green();
    visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, c_border());
    visuals.widgets.inactive.bg_fill = c_card();
    visuals.widgets.hovered.bg_fill = c_soft_2();
    visuals.widgets.active.bg_fill = c_border();
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = vec2(8.0, 6.0);
    style.spacing.button_padding = vec2(12.0, 8.0);
    style.text_styles.insert(
        egui::TextStyle::Body,
        FontId::new(13.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        FontId::new(13.5, fam_med()),
    );
    style.text_styles.insert(
        egui::TextStyle::Small,
        FontId::new(11.5, FontFamily::Proportional),
    );
    ctx.set_style(style);
}

// ---------------------------------------------------------------------------
// UI helpers
// ---------------------------------------------------------------------------
fn surface(fill: Color32, margin: i8, radius: u8, stroke: Stroke) -> egui::Frame {
    egui::Frame {
        inner_margin: Margin::same(margin),
        outer_margin: Margin::ZERO,
        fill,
        stroke,
        corner_radius: CornerRadius::same(radius),
        ..Default::default()
    }
}

fn chip(ui: &mut Ui, text: &str, fill: Color32, color: Color32) {
    egui::Frame {
        inner_margin: Margin::symmetric(8, 4),
        outer_margin: Margin::ZERO,
        fill,
        stroke: Stroke::NONE,
        corner_radius: CornerRadius::same(8),
        ..Default::default()
    }
    .show(ui, |ui| {
        ui.label(stext(text, 10.5, color));
    });
}

fn setup_card(ui: &mut Ui, sel_type: &mut ExamType, sel_mod: &mut Modality, sel_mixed: &mut bool) {
    surface(c_card(), 20, 22, Stroke::new(1.0, c_border())).show(ui, |ui| {
        ui.set_width(ui.available_width());
        step_header(
            ui,
            "01",
            "¿Qué CAP estás preparando?",
            "Elige la especialidad que quieres estudiar.",
        );
        ui.add_space(12.0);
        let inner = ui.available_width();
        let two = inner >= 400.0;
        let cw = if two { (inner - 12.0) / 2.0 } else { inner };
        let ch = if two { 92.0 } else { 78.0 };
        let mut new_type: Option<ExamType> = None;
        if two {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                if choice_card(ui, cw, ch, ChoiceKind::Mercancias, *sel_type == ExamType::Mercancias).clicked() {
                    new_type = Some(ExamType::Mercancias);
                }
                if choice_card(ui, cw, ch, ChoiceKind::Viajeros, *sel_type == ExamType::Viajeros).clicked() {
                    new_type = Some(ExamType::Viajeros);
                }
            });
        } else {
            if choice_card(ui, cw, ch, ChoiceKind::Mercancias, *sel_type == ExamType::Mercancias).clicked() {
                new_type = Some(ExamType::Mercancias);
            }
            ui.add_space(10.0);
            if choice_card(ui, cw, ch, ChoiceKind::Viajeros, *sel_type == ExamType::Viajeros).clicked() {
                new_type = Some(ExamType::Viajeros);
            }
        }
        if let Some(t) = new_type {
            *sel_type = t;
        }
        ui.add_space(20.0);
        step_header(
            ui,
            "02",
            "¿Qué examen necesitas?",
            "La modalidad determina el número y el tiempo del simulacro.",
        );
        ui.add_space(12.0);
        let mut new_mod: Option<Modality> = None;
        if two {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                if choice_card(ui, cw, ch, ChoiceKind::InicialPrimeras, *sel_mod == Modality::InicialPrimeras).clicked() {
                    new_mod = Some(Modality::InicialPrimeras);
                }
                if choice_card(ui, cw, ch, ChoiceKind::Ampliacion, *sel_mod == Modality::Ampliacion).clicked() {
                    new_mod = Some(Modality::Ampliacion);
                }
            });
        } else {
            if choice_card(ui, cw, ch, ChoiceKind::InicialPrimeras, *sel_mod == Modality::InicialPrimeras).clicked() {
                new_mod = Some(Modality::InicialPrimeras);
            }
            ui.add_space(10.0);
            if choice_card(ui, cw, ch, ChoiceKind::Ampliacion, *sel_mod == Modality::Ampliacion).clicked() {
                new_mod = Some(Modality::Ampliacion);
            }
        }
        if let Some(m) = new_mod {
            *sel_mod = m;
        }
        if *sel_mod == Modality::InicialPrimeras {
            ui.add_space(12.0);
            ui.label(rtext(
                "Las 25 preguntas son las primeras de la sección específica en el banco. Elige su posición en el examen:",
                12.0,
                c_muted(),
            ));
            ui.add_space(8.0);
            let gap = 8.0;
            let bw = ((inner - gap) / 2.0).max(90.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                let mixed = *sel_mixed;
                if paint_button(
                    ui,
                    bw,
                    42.0,
                    "Al principio",
                    if !mixed { c_green_tint() } else { c_soft() },
                    if !mixed { c_green() } else { c_text() },
                    Some(if !mixed { c_green() } else { c_border() }),
                    12,
                    13.5,
                    true,
                )
                .clicked()
                    && mixed
                {
                    *sel_mixed = false;
                }
                if paint_button(
                    ui,
                    bw,
                    42.0,
                    "Mezcladas",
                    if mixed { c_green_tint() } else { c_soft() },
                    if mixed { c_green() } else { c_text() },
                    Some(if mixed { c_green() } else { c_border() }),
                    12,
                    13.5,
                    true,
                )
                .clicked()
                    && !mixed
                {
                    *sel_mixed = true;
                }
            });
        }
        ui.add_space(18.0);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
        ui.painter_at(r).rect_filled(r, CornerRadius::ZERO, c_border());
        ui.add_space(12.0);
        ui.label(rtext("Configuración seleccionada", 12.5, c_muted()));
        ui.add_space(3.0);
        ui.label(btext(
            format!("{} · {}", sel_type.full_label(), sel_mod.label()),
            15.0,
            c_navy(),
        ));
        ui.add_space(8.0);
        ui.label(rtext(sel_mod.structure_line(*sel_type, *sel_mixed), 11.5, c_muted()));
    });
}

fn correction_card(ui: &mut Ui, immediate: &mut bool, changed: &mut bool) {
    surface(c_card(), 18, 20, Stroke::new(1.0, c_border())).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(stext("Cómo corregir", 14.5, c_navy()));
        ui.add_space(8.0);
        if correction_selector(ui, immediate) {
            *changed = true;
        }
        ui.add_space(8.0);
        ui.label(rtext(correction_help(*immediate), 12.5, c_muted()));
    });
}

fn start_block(ui: &mut Ui, _t: ExamType, m: Modality, start: &mut bool) {
    let w = ui.available_width();
    if paint_button(ui, w, 56.0, "Comenzar simulacro", c_green(), Color32::WHITE, None, 16, 16.5, true).clicked() {
        *start = true;
    }
    ui.add_space(8.0);
    ui.label(rtext(m.rules_line(), 12.0, c_muted()));
}

fn practice_block(ui: &mut Ui) -> bool {
    let w = ui.available_width();
    paint_button(
        ui,
        w,
        56.0,
        "Practicar por objetivos",
        c_blue(),
        Color32::WHITE,
        None,
        16,
        16.5,
        true,
    )
    .clicked()
}

const SECTIONS_ORDER: [Section; 6] = [
    Section::S1,
    Section::S2,
    Section::S3,
    Section::S4,
    Section::S5,
    Section::S45,
];

fn section_order(s: Section) -> usize {
    SECTIONS_ORDER.iter().position(|x| *x == s).unwrap_or(99)
}

fn section_title(s: Section) -> &'static str {
    match s {
        Section::S1 => "Formación obligatoria común",
        Section::S2 => "Formación obligatoria · Mercancías",
        Section::S3 => "Formación obligatoria · Viajeros",
        Section::S4 => "Formación complementaria · Mercancías",
        Section::S5 => "Formación complementaria · Viajeros",
        Section::S45 => "Formación complementaria común",
    }
}

fn section_subtitle(s: Section) -> &'static str {
    match s {
        Section::S1 => "Obligatoria para camión y autobús",
        Section::S2 => "Solo CAP de mercancías (camión C / C+E)",
        Section::S3 => "Solo CAP de viajeros (autobús D)",
        Section::S4 => "Módulos M1–M6 y M9",
        Section::S5 => "Módulos V1–V3 y V6–V8",
        Section::S45 => "Módulos M7V4 (educación vial) y M8V5 (tacógrafo digital)",
    }
}

fn section_chip(s: Section) -> &'static str {
    match s {
        Section::S1 => "SECCIÓN 1",
        Section::S2 => "SECCIÓN 2",
        Section::S3 => "SECCIÓN 3",
        Section::S4 => "SECCIÓN 4",
        Section::S5 => "SECCIÓN 5",
        Section::S45 => "SECCIONES 4 Y 5",
    }
}

fn select_box(ui: &mut Ui, selected: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
    let p = ui.painter_at(rect);
    let fill = if selected {
        if dark() { c_blue() } else { c_navy() }
    } else {
        c_card()
    };
    let stroke = if selected {
        Stroke::NONE
    } else {
        Stroke::new(1.5, c_muted())
    };
    p.rect(rect, CornerRadius::same(7), fill, stroke, StrokeKind::Inside);
    if selected {
        let c = rect.center();
        let pts = vec![
            pos2(c.x - 5.5, c.y + 0.5),
            pos2(c.x - 1.5, c.y + 4.5),
            pos2(c.x + 5.5, c.y - 4.0),
        ];
        p.add(Shape::line(pts, Stroke::new(2.0, Color32::WHITE)));
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn chevron_button(ui: &mut Ui, open: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(22.0, 26.0), Sense::click());
    let p = ui.painter_at(rect);
    let c = rect.center();
    let col = if resp.hovered() { c_blue() } else { c_muted() };
    if open {
        p.line_segment([pos2(c.x - 5.0, c.y + 3.0), pos2(c.x, c.y - 3.0)], Stroke::new(1.9, col));
        p.line_segment([pos2(c.x, c.y - 3.0), pos2(c.x + 5.0, c.y + 3.0)], Stroke::new(1.9, col));
    } else {
        p.line_segment([pos2(c.x - 5.0, c.y - 3.0), pos2(c.x, c.y + 3.0)], Stroke::new(1.9, col));
        p.line_segment([pos2(c.x, c.y + 3.0), pos2(c.x + 5.0, c.y - 3.0)], Stroke::new(1.9, col));
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn badge_pill(ui: &mut Ui, text: &str, fill: Color32, color: Color32) {
    egui::Frame::new()
        .fill(fill)
        .corner_radius(CornerRadius::same(9))
        .inner_margin(Margin::symmetric(9, 5))
        .show(ui, |ui| {
            ui.add(Label::new(stext(text, 11.5, color)).wrap_mode(egui::TextWrapMode::Extend));
        });
}

fn footer_note(ui: &mut Ui) {
    ui.add_space(14.0);
    ui.label(rtext(
        "Banco oficial del Ministerio de Transportes (marzo 2026). Las preguntas solo tienen efectos informativos. Esta app replica el formato oficial del examen.",
        11.0,
        c_muted(),
    ));
}

fn paint_button(
    ui: &mut Ui,
    width: f32,
    height: f32,
    text: &str,
    fill: Color32,
    text_col: Color32,
    border: Option<Color32>,
    radius: u8,
    size: f32,
    enabled: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(
        vec2(width, height),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    let p = ui.painter_at(rect);
    let hovered = enabled && resp.hovered();
    let mut bg = fill;
    let mut tc = text_col;
    let mut bd = border;
    if !enabled {
        bg = c_soft_2();
        tc = c_muted();
        bd = None;
    } else if hovered {
        bg = fill.gamma_multiply(0.92);
    }
    let st = match bd {
        Some(c) => Stroke::new(1.1, c),
        None => Stroke::NONE,
    };
    p.rect(rect, CornerRadius::same(radius), bg, st, StrokeKind::Inside);
    p.text(rect.center(), Align2::CENTER_CENTER, text, f_semi(size), tc);
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn correction_selector(ui: &mut Ui, immediate: &mut bool) -> bool {
    let w = ui.available_width();
    let gap = 8.0;
    let bw = ((w - gap) / 2.0).max(90.0);
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        let sel = *immediate;
        if paint_button(
            ui,
            bw,
            42.0,
            "Inmediata",
            if sel { c_green_tint() } else { c_soft() },
            if sel { c_green() } else { c_text() },
            Some(if sel { c_green() } else { c_border() }),
            12,
            13.5,
            true,
        )
        .clicked()
            && !sel
        {
            *immediate = true;
            changed = true;
        }
        if paint_button(
            ui,
            bw,
            42.0,
            "Al finalizar",
            if !sel { c_green_tint() } else { c_soft() },
            if !sel { c_green() } else { c_text() },
            Some(if !sel { c_green() } else { c_border() }),
            12,
            13.5,
            true,
        )
        .clicked()
            && sel
        {
            *immediate = false;
            changed = true;
        }
    });
    changed
}

fn correction_help(immediate: bool) -> &'static str {
    if immediate {
        "Corrección inmediata: ves la solución y la explicación al responder cada pregunta."
    } else {
        "Corrección al finalizar: respondes todas las preguntas y ves los resultados al terminar, como en el examen real."
    }
}

fn step_header(ui: &mut Ui, num: &str, title: &str, sub: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        let (rect, _) = ui.allocate_exact_size(vec2(38.0, 38.0), Sense::hover());
        let p = ui.painter_at(rect);
        p.rect_filled(rect, CornerRadius::same(11), c_green_bg());
        p.text(rect.center(), Align2::CENTER_CENTER, num, f_bold(12.5), c_green());
        ui.vertical(|ui| {
            ui.label(btext(title, 16.0, c_navy()));
            ui.add_space(1.0);
            ui.label(rtext(sub, 12.0, c_muted()));
        });
    });
}

#[derive(Clone, Copy)]
enum ChoiceKind {
    Mercancias,
    Viajeros,
    Inicial,
    InicialPrimeras,
    Ampliacion,
}

impl ChoiceKind {
    fn title(self) -> &'static str {
        match self {
            Self::Mercancias => "Mercancías",
            Self::Viajeros => "Viajeros",
            Self::Inicial => "CAP inicial",
            Self::InicialPrimeras => "CAP inicial · Primeras 25",
            Self::Ampliacion => "Ampliación / promoción",
        }
    }
    fn subtitle(self) -> &'static str {
        match self {
            Self::Mercancias => "Camión C / C+E",
            Self::Viajeros => "Autobús D",
            Self::Inicial => "100 preguntas · 2 horas",
            Self::InicialPrimeras => "100 + 3 · 25 primeras de la especialidad",
            Self::Ampliacion => "25 preguntas · 30 minutos",
        }
    }
}

fn choice_card(ui: &mut Ui, w: f32, h: f32, kind: ChoiceKind, selected: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    let hover = resp.hovered();
    let p = ui.painter_at(rect);
    let fill = if selected {
        c_green_tint()
    } else if hover {
        c_soft_2()
    } else {
        c_soft()
    };
    let stroke = if selected {
        Stroke::new(1.6, c_green_line())
    } else if hover {
        Stroke::new(1.2, c_muted())
    } else {
        Stroke::new(1.0, c_border())
    };
    p.rect(rect, CornerRadius::same(16), fill, stroke, StrokeKind::Inside);

    // Icono
    let icon_rect = Rect::from_min_size(pos2(rect.min.x + 14.0, rect.center().y - 12.0), vec2(28.0, 24.0));
    match kind {
        ChoiceKind::Mercancias => truck_icon(&p, icon_rect),
        ChoiceKind::Viajeros => bus_icon(&p, icon_rect),
        ChoiceKind::Inicial | ChoiceKind::InicialPrimeras => memo_icon(&p, icon_rect),
        ChoiceKind::Ampliacion => arrows_icon(&p, icon_rect),
    }

    // Texto con ajuste de línea
    let text_x = rect.min.x + 50.0;
    let right_pad = if selected { 26.0 } else { 12.0 };
    let tw = (rect.max.x - text_x - right_pad).max(40.0);
    let compact = w < 185.0;
    let title_f = f_semi(if compact { 12.5 } else { 14.0 });
    let sub_f = f_reg(if compact { 10.0 } else { 11.0 });
    let tg = p.layout(kind.title().to_owned(), title_f, c_navy(), tw);
    let th = tg.size().y;
    let sg = p.layout(kind.subtitle().to_owned(), sub_f, c_muted(), tw);
    let gap = 2.0;
    let total = th + gap + sg.size().y;
    let top = rect.center().y - total / 2.0;
    p.galley(pos2(text_x, top), tg, c_navy());
    p.galley(pos2(text_x, top + th + gap), sg, c_muted());

    if selected {
        check_circle(&p, pos2(rect.max.x - 16.0, rect.min.y + 16.0), 8.5);
    }
    if hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

#[derive(Clone, Copy)]
enum MenuIcon {
    Target,
    Repeat,
    Bookmark,
    Save,
    Clock,
}

fn menu_card(
    ui: &mut Ui,
    failed_n: usize,
    saved_q_n: usize,
    saved_g_n: usize,
    history_n: usize,
) -> Option<usize> {
    let w = ui.available_width();
    let items: [(&str, String, MenuIcon, bool); 4] = [
        (
            "Repasar fallos",
            if failed_n == 0 {
                "Sin fallos guardados todavía".to_string()
            } else {
                format!("{} preguntas falladas guardadas", failed_n)
            },
            MenuIcon::Repeat,
            failed_n > 0,
        ),
        (
            "Preguntas guardadas",
            if saved_q_n == 0 {
                "Marca preguntas con 💾 para repasarlas aquí".to_string()
            } else {
                format!("{} preguntas guardadas para repasar", saved_q_n)
            },
            MenuIcon::Bookmark,
            saved_q_n > 0,
        ),
        (
            "Partidas guardadas",
            if saved_g_n == 0 {
                "No hay tests a medias".to_string()
            } else {
                format!("{} partidas a medias para continuar", saved_g_n)
            },
            MenuIcon::Save,
            saved_g_n > 0,
        ),
        (
            "Historial",
            if history_n == 0 {
                "Aún no has hecho ningún test".to_string()
            } else {
                format!("{} tests realizados", history_n)
            },
            MenuIcon::Clock,
            true,
        ),
    ];
    let row_h = 66.0;
    let pad_y = 6.0;
    let total_h = items.len() as f32 * row_h + pad_y * 2.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w, total_h), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect(rect, CornerRadius::same(20), c_card(), Stroke::new(1.0, c_border()), StrokeKind::Inside);

    let mut clicked = None;
    for (i, (title, sub, icon, enabled)) in items.iter().enumerate() {
        let r = Rect::from_min_size(
            pos2(rect.min.x + 1.0, rect.min.y + pad_y + i as f32 * row_h),
            vec2(rect.width() - 2.0, row_h),
        );
        let resp = ui.interact(
            r,
            ui.id().with(("menu_row", i)),
            if *enabled { Sense::click() } else { Sense::hover() },
        );
        let hover = *enabled && resp.hovered();
        let p = ui.painter_at(r);
        if hover {
            p.rect(
                r,
                CornerRadius::same(15),
                c_soft(),
                Stroke::NONE,
                StrokeKind::Inside,
            );
        }
        let tile = Rect::from_min_size(pos2(r.min.x + 14.0, r.center().y - 18.0), vec2(36.0, 36.0));
        let icon_col = if *enabled {
            c_green()
        } else {
            c_muted()
        };
        p.rect_filled(tile, CornerRadius::same(11), c_green_bg());
        draw_menu_icon(&p, tile, *icon, icon_col);

        let tx = r.min.x + 62.0;
        p.text(
            pos2(tx, r.center().y - 10.0),
            Align2::LEFT_CENTER,
            *title,
            f_semi(13.5),
            if *enabled { c_navy() } else { c_muted() },
        );
        p.text(
            pos2(tx, r.center().y + 11.0),
            Align2::LEFT_CENTER,
            sub,
            f_reg(11.0),
            c_muted(),
        );
        let cx = r.max.x - 20.0;
        let cy = r.center().y;
        let col = if hover {
            c_green()
        } else {
            c_muted()
        };
        p.line_segment([pos2(cx - 3.0, cy - 5.0), pos2(cx + 2.0, cy)], Stroke::new(1.8, col));
        p.line_segment([pos2(cx + 2.0, cy), pos2(cx - 3.0, cy + 5.0)], Stroke::new(1.8, col));
        if hover {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            clicked = Some(i);
        }
        if i + 1 < items.len() {
            let sep = Rect::from_min_size(pos2(r.min.x + 62.0, r.max.y), vec2(r.width() - 78.0, 1.0));
            p.rect_filled(sep, CornerRadius::ZERO, c_border());
        }
    }
    clicked
}

/// Cambia el tema claro/oscuro y devuelve el valor que se guarda ("dark" o "light").
fn toggle_theme(ctx: &egui::Context) -> Option<String> {
    let nd = !dark();
    set_dark_theme(nd);
    ctx.set_theme(if nd { egui::ThemePreference::Dark } else { egui::ThemePreference::Light });
    setup_style(ctx);
    ctx.request_repaint();
    Some(if nd { "dark".into() } else { "light".into() })
}

/// Botón de cerrar (X) de la barra superior del test.
fn close_button(ui: &mut Ui) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::click());
    let p = ui.painter_at(rect);
    let hover = resp.hovered();
    if hover {
        p.rect_filled(rect, CornerRadius::same(12), c_soft_2());
    }
    let col = if hover { c_navy() } else { c_text() };
    let c = rect.center();
    let r = 8.5;
    p.line_segment([pos2(c.x - r, c.y - r), pos2(c.x + r, c.y + r)], Stroke::new(2.2, col));
    p.line_segment([pos2(c.x + r, c.y - r), pos2(c.x - r, c.y + r)], Stroke::new(2.2, col));
    if hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

/// Botón del mapa de preguntas: cuadrícula de 4 cuadros (Verde si el mapa está abierto).
fn map_button(ui: &mut Ui, open: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::click());
    let p = ui.painter_at(rect);
    let hover = resp.hovered();
    let fill = if open {
        c_green_bg()
    } else if hover {
        c_soft_2()
    } else {
        c_card()
    };
    let stroke = Stroke::new(
        1.1,
        if open {
            c_green_line()
        } else if hover {
            c_green_line()
        } else {
            c_border()
        },
    );
    p.rect(rect, CornerRadius::same(12), fill, stroke, StrokeKind::Inside);
    let col = if open { c_green() } else { c_navy() };
    let s = 5.0;
    let t = 2.5;
    let c = rect.center();
    for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let q = Rect::from_center_size(
            pos2(c.x + dx * (s + t) / 2.0, c.y + dy * (s + t) / 2.0),
            vec2(s, s),
        );
        p.rect_filled(q, CornerRadius::same(1), col);
    }
    if hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.on_hover_text(if open {
        "Cerrar el mapa de preguntas"
    } else {
        "Mapa de las preguntas"
    })
}

#[derive(Clone, Copy)]
enum FooterKind {
    Prev,
    Finish,
    Next,
}

/// Botón del pie del test (Anterior, Finalizar, Siguiente).
fn footer_button(
    ui: &mut Ui,
    width: f32,
    height: f32,
    label: &str,
    kind: FooterKind,
    enabled: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(
        vec2(width, height),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    let p = ui.painter_at(rect);
    let hover = enabled && resp.hovered();
    let (fill, text_col, border) = match kind {
        FooterKind::Prev => {
            if !enabled {
                (Color32::TRANSPARENT, c_muted(), Some(c_border()))
            } else if hover {
                (c_soft_2(), c_navy(), Some(c_green_line()))
            } else {
                (c_card(), c_text(), Some(c_border()))
            }
        }
        FooterKind::Finish => {
            if hover {
                (c_green_bg(), c_green(), Some(c_green_line()))
            } else {
                (c_green_tint(), c_green(), Some(c_green_line()))
            }
        }
        FooterKind::Next => {
            if !enabled {
                (c_soft_2(), c_muted(), None)
            } else if hover {
                (c_green().gamma_multiply(0.9), Color32::WHITE, None)
            } else {
                (c_green(), Color32::WHITE, None)
            }
        }
    };
    let st = match border {
        Some(c) => Stroke::new(1.1, c),
        None => Stroke::NONE,
    };
    p.rect(rect, CornerRadius::same(16), fill, st, StrokeKind::Inside);
    let size = match kind {
        FooterKind::Next => 15.5,
        FooterKind::Finish => 14.5,
        FooterKind::Prev => 13.5,
    };
    // Icono dibujado (triángulo o visto) + texto, centrados en el botón.
    let galley = p.layout(label.to_owned(), f_semi(size), text_col, f32::INFINITY);
    let tw = galley.size().x;
    let th = galley.size().y;
    let icon_w = 14.0;
    let gap = 7.0;
    let total_w = icon_w + gap + tw;
    let x0 = rect.center().x - total_w / 2.0;
    let cy = rect.center().y;
    let icon_cx = x0 + icon_w / 2.0;
    match kind {
        FooterKind::Prev | FooterKind::Next => {
            let dir = if matches!(kind, FooterKind::Next) { 1.0 } else { -1.0 };
            let r = 6.5;
            p.add(Shape::convex_polygon(
                vec![
                    pos2(icon_cx + dir * r, cy),
                    pos2(icon_cx - dir * r * 0.65, cy - r * 0.95),
                    pos2(icon_cx - dir * r * 0.65, cy + r * 0.95),
                ],
                text_col,
                Stroke::NONE,
            ));
        }
        FooterKind::Finish => {
            let w = 1.9;
            p.line_segment(
                [pos2(icon_cx - 6.0, cy + 0.5), pos2(icon_cx - 1.8, cy + 4.6)],
                Stroke::new(w, text_col),
            );
            p.line_segment(
                [pos2(icon_cx - 1.8, cy + 4.6), pos2(icon_cx + 6.4, cy - 4.6)],
                Stroke::new(w, text_col),
            );
        }
    }
    p.galley(pos2(x0 + icon_w + gap, cy - th / 2.0), galley, text_col);
    if hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

/// Botón de guardar la pregunta para repasar: solo un emoji (💾 guardar).
fn bookmark_button(ui: &mut Ui, saved: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(44.0, 38.0), Sense::click());
    let p = ui.painter_at(rect);
    let hover = resp.hovered();
    let fill = if saved {
        c_amber_bg()
    } else if hover {
        c_soft_2()
    } else {
        c_card()
    };
    let stroke = Stroke::new(
        1.1,
        if saved {
            c_amber()
        } else if hover {
            c_green_line()
        } else {
            c_border()
        },
    );
    p.rect(rect, CornerRadius::same(12), fill, stroke, StrokeKind::Inside);
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        "💾",
        f_reg(20.0),
        c_navy(),
    );
    if hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp.on_hover_text(if saved {
        "Guardada para repasar (pulsa para quitarla)"
    } else {
        "Guardar para repasar después"
    })
}

/// Botón de tema: solo un emoji (luna si el tema es claro, sol si es oscuro).
fn theme_toggle_button(ui: &mut Ui) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::click());
    let p = ui.painter_at(rect);
    let hover = resp.hovered();
    let fill = if hover { c_soft_2() } else { c_card() };
    let stroke = Stroke::new(1.1, if hover { c_green_line() } else { c_border() });
    p.rect(rect, CornerRadius::same(12), fill, stroke, StrokeKind::Inside);
    let emoji = if dark() { "☀" } else { "🌙" };
    p.text(rect.center(), Align2::CENTER_CENTER, emoji, f_reg(20.0), c_navy());
    if hover {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn top_bar(ui: &mut Ui, title: &str) -> bool {
    let w = ui.available_width();
    let mut back = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        if paint_button(ui, 86.0, 38.0, "< Volver", c_card(), c_text(), Some(c_border()), 12, 13.5, true).clicked() {
            back = true;
        }
        let tw = (w - 94.0).max(60.0);
        ui.allocate_ui_with_layout(
            vec2(tw, 38.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.add(egui::Label::new(btext(title, 17.0, c_navy())).truncate());
            },
        );
    });
    back
}

#[derive(Clone, Copy, PartialEq)]
enum OptStyle {
    Normal,
    Selected,
    Correct,
    Wrong,
    Dim,
}

fn option_row(ui: &mut Ui, letter: &str, text: &str, style: OptStyle, enabled: bool) -> egui::Response {
    let width = ui.available_width();
    let (fill, border, text_col, badge_fill, badge_col) = match style {
        OptStyle::Normal => (c_card(), c_border(), c_navy(), c_soft_2(), c_muted()),
        OptStyle::Selected => (c_green_tint(), c_green_line(), c_navy(), c_green(), Color32::WHITE),
        OptStyle::Correct => (
            c_green_bg(),
            c_green_line(),
            c_ok_text(),
            c_green(),
            Color32::WHITE,
        ),
        OptStyle::Wrong => (
            c_red_bg(),
            c_red(),
            c_bad_text(),
            c_red(),
            Color32::WHITE,
        ),
        OptStyle::Dim => (
            c_soft(),
            c_border(),
            c_muted(),
            c_soft_2(),
            c_muted(),
        ),
    };
    let pad = 16.0;
    let badge_w = 30.0;
    let text_w = (width - pad * 2.0 - badge_w - 14.0).max(60.0);
    let galley = ui
        .painter()
        .layout(text.to_owned(), f_med(16.0), text_col, text_w);
    let h = (galley.size().y + pad * 2.0).max(60.0);
    let (rect, resp) = ui.allocate_exact_size(
        vec2(width, h),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    let hovered = enabled && resp.hovered();
    let p = ui.painter_at(rect);
    let mut bg = fill;
    let mut bd = border;
    if hovered {
        bg = c_green_tint();
        bd = c_green_line();
    }
    p.rect(
        rect,
        CornerRadius::same(22),
        bg,
        Stroke::new(if hovered { 1.6 } else { 1.1 }, bd),
        StrokeKind::Inside,
    );
    let bc = pos2(rect.min.x + pad + badge_w / 2.0, rect.center().y);
    p.circle_filled(bc, badge_w / 2.0, badge_fill);
    p.text(bc, Align2::CENTER_CENTER, letter, f_bold(13.5), badge_col);
    let tp = pos2(
        rect.min.x + pad + badge_w + 14.0,
        rect.center().y - galley.size().y / 2.0,
    );
    p.galley(tp, galley, text_col);
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn group_row(ui: &mut Ui, title: &str, subtitle: &str, selected: bool) -> egui::Response {
    let w = ui.available_width();
    let stroke = if selected {
        Stroke::new(1.6, c_green_line())
    } else {
        Stroke::new(1.0, c_border())
    };
    let fill = if selected { c_green_tint() } else { c_soft() };
    let ir = surface(fill, 11, 14, stroke).show(ui, |ui| {
        ui.set_width((w - 6.0).max(80.0));
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
            let p = ui.painter_at(r);
            if selected {
                check_circle(&p, r.center(), 9.0);
            } else {
                p.circle_stroke(r.center(), 8.5, Stroke::new(1.6, c_muted()));
            }
            ui.vertical(|ui| {
                ui.set_width((ui.available_width() - 4.0).max(80.0));
                ui.label(stext(title, 13.0, if selected { c_green() } else { c_navy() }));
                ui.add_space(1.0);
                ui.label(rtext(subtitle, 11.0, c_muted()));
            });
        });
    });
    let resp = ir.response.interact(Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

fn status_badge(ui: &mut Ui, passed: bool) {
    let (rect, _) = ui.allocate_exact_size(vec2(112.0, 40.0), Sense::hover());
    let p = ui.painter_at(rect);
    let (fill, col, txt) = if passed {
        (c_green_bg(), c_green(), "APTO")
    } else {
        (c_red_bg(), c_red(), "NO APTO")
    };
    p.rect_filled(rect, CornerRadius::same(12), fill);
    p.text(rect.center(), Align2::CENTER_CENTER, txt, f_bold(17.0), col);
}

fn stat_grid(ui: &mut Ui, stats: &[(&str, String, Color32)]) {
    let w = ui.available_width();
    let cols = if w >= 400.0 { stats.len().max(1) } else { 2 };
    let gap = 8.0;
    let cw = ((w - gap * (cols as f32 - 1.0)) / cols as f32).max(80.0);
    let mut first = true;
    for chunk in stats.chunks(cols) {
        if !first {
            ui.add_space(gap);
        }
        first = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (label, value, color) in chunk {
                stat_box(ui, cw, 78.0, label, value, *color);
            }
        });
    }
}

fn stat_box(ui: &mut Ui, w: f32, h: f32, label: &str, value: &str, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect(
        rect,
        CornerRadius::same(14),
        c_soft(),
        Stroke::new(1.0, c_border()),
        StrokeKind::Inside,
    );
    p.text(
        pos2(rect.min.x + 12.0, rect.min.y + 12.0),
        Align2::LEFT_TOP,
        label,
        f_reg(10.5),
        c_muted(),
    );
    p.text(
        pos2(rect.min.x + 12.0, rect.max.y - 12.0),
        Align2::LEFT_BOTTOM,
        value,
        f_bold(20.0),
        color,
    );
}

fn history_row(ui: &mut Ui, e: &HistoryEntry) {
    let w = ui.available_width();
    surface(c_card(), 14, 18, Stroke::new(1.0, c_border())).show(ui, |ui| {
        ui.set_width((w - 6.0).max(80.0));
        ui.horizontal(|ui| {
            let right_w = 104.0;
            let left_w = (ui.available_width() - right_w - 8.0).max(80.0);
            ui.vertical(|ui| {
                ui.set_width(left_w);
                ui.label(stext(&e.title, 13.5, c_navy()));
                ui.add_space(2.0);
                ui.label(rtext(
                    format!(
                        "{} · {} · {}",
                        fmt_date(e.ts),
                        e.kind,
                        if e.immediate { "Corrección inmediata" } else { "Al finalizar" }
                    ),
                    11.0,
                    c_muted(),
                ));
                ui.add_space(2.0);
                ui.label(rtext(
                    format!("{} aciertos · {} fallos · {} en blanco", e.correct, e.wrong, e.blank),
                    11.0,
                    c_muted(),
                ));
            });
            ui.vertical(|ui| {
                ui.set_width(right_w);
                ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                    ui.label(btext(format!("{} pts", fmt_score(e.score)), 17.0, c_navy()));
                    ui.add_space(2.0);
                    if e.kind == "Simulacro" {
                        if e.passed {
                            chip(ui, "APTO", c_green_bg(), c_green());
                        } else {
                            chip(ui, "NO APTO", c_red_bg(), c_red());
                        }
                    } else if e.passed {
                        chip(ui, "Bien", c_green_bg(), c_green());
                    } else {
                        chip(ui, "A repasar", c_amber_bg(), c_amber());
                    }
                });
            });
        });
    });
}

// ---------------------------------------------------------------------------
// Icons (dibujados con el painter)
// ---------------------------------------------------------------------------
fn check_circle(p: &egui::Painter, c: Pos2, r: f32) {
    p.circle_filled(c, r, c_green());
    p.line_segment(
        [pos2(c.x - r * 0.45, c.y + r * 0.02), pos2(c.x - r * 0.12, c.y + r * 0.36)],
        Stroke::new(1.8, Color32::WHITE),
    );
    p.line_segment(
        [pos2(c.x - r * 0.12, c.y + r * 0.36), pos2(c.x + r * 0.48, c.y - r * 0.34)],
        Stroke::new(1.8, Color32::WHITE),
    );
}

#[allow(dead_code)]
fn cap_icon(p: &egui::Painter, c: Pos2, size: f32, color: Color32) {
    let w = size * 0.5;
    let pts = vec![
        pos2(c.x, c.y - w * 0.55),
        pos2(c.x + w * 1.05, c.y - w * 0.08),
        pos2(c.x, c.y + w * 0.40),
        pos2(c.x - w * 1.05, c.y - w * 0.08),
    ];
    p.add(Shape::convex_polygon(pts, color, Stroke::NONE));
    let base = Rect::from_min_max(
        pos2(c.x - w * 0.42, c.y + w * 0.16),
        pos2(c.x + w * 0.42, c.y + w * 0.62),
    );
    p.rect_filled(
        base,
        CornerRadius {
            nw: 2,
            ne: 2,
            sw: 10,
            se: 10,
        },
        color,
    );
    p.line_segment(
        [pos2(c.x + w * 0.98, c.y - w * 0.08), pos2(c.x + w * 0.98, c.y + w * 0.42)],
        Stroke::new(2.0, color),
    );
    p.circle_filled(pos2(c.x + w * 0.98, c.y + w * 0.45), 2.6, color);
}

fn truck_icon(p: &egui::Painter, r: Rect) {
    let w = r.width();
    let h = r.height();
    let dark = Color32::from_rgb(30, 41, 59);
    let body = Rect::from_min_max(
        pos2(r.min.x + 0.06 * w, r.min.y + 0.24 * h),
        pos2(r.min.x + 0.64 * w, r.min.y + 0.70 * h),
    );
    p.rect_filled(body, CornerRadius::same(3), Color32::from_rgb(245, 158, 11));
    let cab = Rect::from_min_max(
        pos2(r.min.x + 0.68 * w, r.min.y + 0.38 * h),
        pos2(r.min.x + 0.98 * w, r.min.y + 0.70 * h),
    );
    p.rect_filled(cab, CornerRadius::same(3), Color32::from_rgb(59, 130, 246));
    let win = Rect::from_min_max(
        pos2(r.min.x + 0.74 * w, r.min.y + 0.44 * h),
        pos2(r.min.x + 0.90 * w, r.min.y + 0.54 * h),
    );
    p.rect_filled(win, CornerRadius::same(1), Color32::WHITE);
    p.circle_filled(pos2(r.min.x + 0.22 * w, r.min.y + 0.76 * h), 0.14 * h, dark);
    p.circle_filled(pos2(r.min.x + 0.80 * w, r.min.y + 0.76 * h), 0.14 * h, dark);
}

fn bus_icon(p: &egui::Painter, r: Rect) {
    let w = r.width();
    let h = r.height();
    let blue = Color32::from_rgb(59, 130, 246);
    let dark = Color32::from_rgb(30, 41, 59);
    let body = Rect::from_min_max(
        pos2(r.min.x + 0.10 * w, r.min.y + 0.12 * h),
        pos2(r.min.x + 0.90 * w, r.min.y + 0.76 * h),
    );
    p.rect_filled(body, CornerRadius::same(5), blue);
    let wy0 = r.min.y + 0.22 * h;
    let wy1 = r.min.y + 0.44 * h;
    for k in 0..3 {
        let x0 = r.min.x + (0.18 + 0.23 * k as f32) * w;
        let x1 = x0 + 0.17 * w;
        p.rect_filled(
            Rect::from_min_max(pos2(x0, wy0), pos2(x1, wy1)),
            CornerRadius::same(2),
            Color32::WHITE,
        );
    }
    p.circle_filled(pos2(r.min.x + 0.28 * w, r.min.y + 0.80 * h), 0.12 * h, dark);
    p.circle_filled(pos2(r.min.x + 0.72 * w, r.min.y + 0.80 * h), 0.12 * h, dark);
}

fn memo_icon(p: &egui::Painter, r: Rect) {
    let w = r.width();
    let h = r.height();
    let body = Rect::from_min_max(
        pos2(r.min.x + 0.16 * w, r.min.y + 0.10 * h),
        pos2(r.min.x + 0.80 * w, r.min.y + 0.88 * h),
    );
    p.rect_filled(body, CornerRadius::same(3), Color32::from_rgb(226, 232, 242));
    p.rect_stroke(
        body,
        CornerRadius::same(3),
        Stroke::new(1.2, Color32::from_rgb(148, 163, 184)),
        StrokeKind::Inside,
    );
    for k in 0..3 {
        let y = r.min.y + (0.28 + 0.16 * k as f32) * h;
        p.line_segment(
            [pos2(r.min.x + 0.26 * w, y), pos2(r.min.x + 0.68 * w, y)],
            Stroke::new(1.5, Color32::from_rgb(120, 140, 165)),
        );
    }
    let pts = vec![
        pos2(r.min.x + 0.58 * w, r.min.y + 0.80 * h),
        pos2(r.min.x + 0.90 * w, r.min.y + 0.44 * h),
        pos2(r.min.x + 0.98 * w, r.min.y + 0.56 * h),
        pos2(r.min.x + 0.68 * w, r.min.y + 0.92 * h),
    ];
    p.add(Shape::convex_polygon(
        pts,
        Color32::from_rgb(245, 158, 11),
        Stroke::NONE,
    ));
    p.line_segment(
        [
            pos2(r.min.x + 0.58 * w, r.min.y + 0.80 * h),
            pos2(r.min.x + 0.68 * w, r.min.y + 0.92 * h),
        ],
        Stroke::new(2.0, Color32::from_rgb(234, 88, 12)),
    );
}

fn arrows_icon(p: &egui::Painter, r: Rect) {
    let w = r.width();
    let h = r.height();
    let body = Rect::from_min_max(
        pos2(r.min.x + 0.10 * w, r.min.y + 0.16 * h),
        pos2(r.min.x + 0.90 * w, r.min.y + 0.84 * h),
    );
    p.rect_filled(body, CornerRadius::same(5), Color32::from_rgb(59, 130, 246));
    let white = Color32::WHITE;
    let y1 = r.min.y + 0.38 * h;
    p.line_segment(
        [pos2(r.min.x + 0.26 * w, y1), pos2(r.min.x + 0.72 * w, y1)],
        Stroke::new(2.0, white),
    );
    p.add(Shape::convex_polygon(
        vec![
            pos2(r.min.x + 0.72 * w, y1 - 0.10 * h),
            pos2(r.min.x + 0.84 * w, y1),
            pos2(r.min.x + 0.72 * w, y1 + 0.10 * h),
        ],
        white,
        Stroke::NONE,
    ));
    let y2 = r.min.y + 0.62 * h;
    p.line_segment(
        [pos2(r.min.x + 0.74 * w, y2), pos2(r.min.x + 0.28 * w, y2)],
        Stroke::new(2.0, white),
    );
    p.add(Shape::convex_polygon(
        vec![
            pos2(r.min.x + 0.28 * w, y2 - 0.10 * h),
            pos2(r.min.x + 0.16 * w, y2),
            pos2(r.min.x + 0.28 * w, y2 + 0.10 * h),
        ],
        white,
        Stroke::NONE,
    ));
}

fn draw_menu_icon(p: &egui::Painter, tile: Rect, icon: MenuIcon, col: Color32) {
    let c = tile.center();
    match icon {
        MenuIcon::Target => {
            p.circle_stroke(c, 8.0, Stroke::new(2.0, col));
            p.circle_filled(c, 3.0, col);
        }
        MenuIcon::Repeat => {
            let a1 = pos2(c.x - 7.0, c.y - 2.5);
            let a2 = pos2(c.x + 5.0, c.y - 2.5);
            p.line_segment([a1, a2], Stroke::new(2.0, col));
            p.add(Shape::convex_polygon(
                vec![
                    pos2(a2.x - 1.0, a2.y - 4.0),
                    pos2(a2.x + 3.0, a2.y),
                    pos2(a2.x - 1.0, a2.y + 4.0),
                ],
                col,
                Stroke::NONE,
            ));
            let b1 = pos2(c.x + 7.0, c.y + 2.5);
            let b2 = pos2(c.x - 5.0, c.y + 2.5);
            p.line_segment([b1, b2], Stroke::new(2.0, col));
            p.add(Shape::convex_polygon(
                vec![
                    pos2(b2.x + 1.0, b2.y - 4.0),
                    pos2(b2.x - 3.0, b2.y),
                    pos2(b2.x + 1.0, b2.y + 4.0),
                ],
                col,
                Stroke::NONE,
            ));
        }
        MenuIcon::Bookmark => {
            let pts = vec![
                pos2(c.x - 5.5, c.y - 8.0),
                pos2(c.x + 5.5, c.y - 8.0),
                pos2(c.x + 5.5, c.y + 8.0),
                pos2(c.x, c.y + 3.5),
                pos2(c.x - 5.5, c.y + 8.0),
            ];
            p.add(Shape::convex_polygon(
                vec![pts[0], pts[1], pts[2], pts[3], pts[4]],
                col,
                Stroke::NONE,
            ));
        }
        MenuIcon::Save => {
            let r = Rect::from_center_size(c, vec2(15.0, 15.0));
            p.rect(r, CornerRadius::same(2), col, Stroke::NONE, StrokeKind::Inside);
            let inner = Rect::from_min_size(pos2(r.min.x + 3.0, r.min.y + 2.0), vec2(9.0, 5.0));
            p.rect_filled(inner, CornerRadius::same(1), c_green_bg());
            let bottom = Rect::from_min_size(pos2(r.min.x + 3.5, r.min.y + 9.5), vec2(8.0, 4.0));
            p.rect_filled(bottom, CornerRadius::same(1), c_green_bg());
        }
        MenuIcon::Clock => {
            p.circle_stroke(c, 8.0, Stroke::new(2.0, col));
            p.line_segment([c, pos2(c.x, c.y - 4.5)], Stroke::new(2.0, col));
            p.line_segment([c, pos2(c.x + 3.5, c.y + 1.5)], Stroke::new(2.0, col));
        }
    }
}

// ---------------------------------------------------------------------------
// Data helpers / utils
// ---------------------------------------------------------------------------
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next_u64() % n as u64) as usize
        }
    }
}

fn shuffle<T>(v: &mut [T], rng: &mut Rng) {
    for i in (1..v.len()).rev() {
        let j = rng.below(i + 1);
        v.swap(i, j);
    }
}

fn seed() -> u64 {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9E37_79B9_7F4A_7C15);
    let addr = &now as *const u64 as u64;
    now ^ addr.rotate_left(17) ^ 0xA5A5_5A5A_1234_5678
}

fn now_ts() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn fmt_date(ts: i64) -> String {
    chrono::DateTime::from_timestamp(ts, 0)
        .map(|dt| dt.with_timezone(&chrono::Local).format("%d/%m/%Y %H:%M").to_string())
        .unwrap_or_default()
}

fn fmt_score(score: f32) -> String {
    let s = if score.abs() < 0.005 { 0.0 } else { score };
    format!("{:.2}", s).replace('.', ",")
}

fn fmt_time(secs: u64) -> String {
    let m = secs / 60;
    let s = secs % 60;
    format!("{:02}:{:02}", m, s)
}

/// Tiempo con horas cuando hace falta: "1:59:52" o "02:15".
fn fmt_clock(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{}:{:02}:{:02}", h, m, s)
    } else {
        format!("{:02}:{:02}", m, s)
    }
}

fn fmt_int(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    let len = s.len();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (len - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    out
}


// ---------------------------------------------------------------------------
// Selección oficial de preguntas
// ---------------------------------------------------------------------------
fn objective_pools(bank: &Bank, section: Section) -> Vec<(&'static str, Vec<usize>)> {
    OBJECTIVES
        .iter()
        .filter(|o| o.section == section)
        .map(|o| {
            let ids: Vec<usize> = bank
                .questions
                .iter()
                .enumerate()
                .filter(|(_, q)| q.section == section && q.objective == o.key)
                .map(|(i, _)| i)
                .collect();
            (o.key, ids)
        })
        .filter(|(_, ids)| !ids.is_empty())
        .collect()
}

/// Reparte `quota` preguntas entre objetivos: al menos 1 por objetivo y el resto
/// proporcional al tamaño de cada objetivo (método del resto mayor).
fn allocate_quota(counts: &[usize], quota: usize) -> Vec<usize> {
    let n = counts.len();
    if n == 0 {
        return Vec::new();
    }
    let mut alloc = vec![0usize; n];
    if quota <= n {
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&a, &b| counts[b].cmp(&counts[a]));
        for &i in order.iter().take(quota) {
            alloc[i] = 1;
        }
        return alloc;
    }
    let total: usize = counts.iter().sum();
    for a in alloc.iter_mut() {
        *a = 1;
    }
    if total == 0 {
        return alloc;
    }
    let remaining = quota - n;
    let mut frac: Vec<(usize, f64)> = Vec::with_capacity(n);
    let mut assigned = 0usize;
    for i in 0..n {
        let exact = remaining as f64 * counts[i] as f64 / total as f64;
        let floor = exact.floor();
        let base = (floor as usize).min(counts[i].saturating_sub(1));
        alloc[i] += base;
        assigned += base;
        frac.push((i, exact - floor));
    }
    let mut left = remaining.saturating_sub(assigned);
    frac.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(counts[b.0].cmp(&counts[a.0]))
    });
    let mut k = 0usize;
    while left > 0 && !frac.is_empty() && k < 100_000 {
        let i = frac[k % frac.len()].0;
        if alloc[i] < counts[i] {
            alloc[i] += 1;
            left -= 1;
        }
        k += 1;
    }
    alloc
}

/// Elige `quota` preguntas de una sección garantizando al menos una por objetivo.
fn select_by_objectives(bank: &Bank, section: Section, quota: usize, rng: &mut Rng) -> Vec<usize> {
    let pools = objective_pools(bank, section);
    let counts: Vec<usize> = pools.iter().map(|(_, ids)| ids.len()).collect();
    let available: usize = counts.iter().sum();
    let alloc = allocate_quota(&counts, quota.min(available));
    let mut out = Vec::new();
    for ((_, ids), n) in pools.iter().zip(alloc.iter()) {
        let mut v = ids.clone();
        shuffle(&mut v, rng);
        v.truncate(*n);
        out.extend(v);
    }
    out
}

fn select_random(
    bank: &Bank,
    section: Section,
    n: usize,
    exclude: &[usize],
    rng: &mut Rng,
) -> Vec<usize> {
    let mut pool: Vec<usize> = bank
        .questions
        .iter()
        .enumerate()
        .filter(|(i, q)| q.section == section && !exclude.contains(i))
        .map(|(i, _)| i)
        .collect();
    shuffle(&mut pool, rng);
    pool.truncate(n);
    pool
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn official_exam_structure() {
        let bk = bank();
        let mut rng = Rng::new(2026);
        for t in [ExamType::Mercancias, ExamType::Viajeros] {
            let common = select_by_objectives(bk, Section::S1, 75, &mut rng);
            let spec = select_by_objectives(bk, t.specialty_section(), 25, &mut rng);
            assert_eq!(common.len(), 75);
            assert_eq!(spec.len(), 25);
            let mut all = common.clone();
            all.extend(spec.clone());
            all.sort_unstable();
            all.dedup();
            assert_eq!(all.len(), 100, "sin preguntas repetidas");

            for o in OBJECTIVES.iter().filter(|o| o.section == Section::S1) {
                assert!(
                    common.iter().any(|&i| bk.questions[i].objective == o.key),
                    "falta el objetivo común {}",
                    o.key
                );
            }
            for o in OBJECTIVES.iter().filter(|o| o.section == t.specialty_section()) {
                assert!(
                    spec.iter().any(|&i| bk.questions[i].objective == o.key),
                    "falta el objetivo de especialidad {}",
                    o.key
                );
            }

            // Ampliación: 25 preguntas de la especialidad, con todos sus objetivos.
            let amp = select_by_objectives(bk, t.specialty_section(), 25, &mut rng);
            assert_eq!(amp.len(), 25);
            for o in OBJECTIVES.iter().filter(|o| o.section == t.specialty_section()) {
                assert!(
                    amp.iter().any(|&i| bk.questions[i].objective == o.key),
                    "ampliación sin objetivo {}",
                    o.key
                );
            }

            // Reserva: 3 preguntas distintas de las 100 que puntúan.
            let r1 = select_random(bk, Section::S1, 2, &all, &mut rng);
            let r2 = select_random(bk, t.specialty_section(), 1, &all, &mut rng);
            assert_eq!(r1.len(), 2);
            assert_eq!(r2.len(), 1);
            for i in r1.iter().chain(r2.iter()) {
                assert!(!all.contains(i));
            }
        }
    }
}
