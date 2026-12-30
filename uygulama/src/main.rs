#![windows_subsystem = "windows"]
//! Hızlı Başlatıcı: her yerden bir tuşla açılır, program, dosya ve Windows ayarı bulur.

mod arama;

use arama::{hesapla, puan, sade, Oge, Tur as OgeTur};
use corseus_ortak::{
    depo::{bitti, Depo, Is},
    dil::iki,
    dosya::{self, Neyi},
    egui::{self, pos2, vec2, Align2, Color32, ColorImage, FontSelection, Id, Key, Modifiers, Rect, RichText, ScrollArea, Sense, Stroke, TextureHandle, Ui, UiBuilder, WidgetInfo, WidgetType},
    ikif,
    kabuk::{self, Bicim, Bilgi, Kabuk, Uygulama},
    menu,
    tema::{self, ikon, kalin, yazi, Tur},
    ton,
    tus::{self, Kisayol, Kisayollar},
    win,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        mpsc::{channel, Receiver, Sender},
        Arc,
    },
};

static BILGI: Bilgi = Bilgi {
    kimlik: "HizliBaslatici",
    ad: ("Hızlı Başlatıcı", "Quick Launcher"),
    surum: env!("CARGO_PKG_VERSION"),
    simge: include_bytes!(concat!(env!("OUT_DIR"), "/simge64.rgba")),
    takim: [0xF4F1EA, 0xEAE5DA, 0xFFFFFF, 0xE6E0D3, 0xCFC7B6, 0x1C2233, 0x5B6172, 0x2B57D6, 0x2449BA, 0x6E93FF, 0x1A3590],
    boy: [720.0, 520.0],
    en_az: [720.0, 520.0],
    tepsili: true,
    yazilar: &[],
};

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Ayar {
    kisayol: Kisayol,
    dosyalar: bool,
    web: bool,
    ek: Vec<PathBuf>,
    /// yol → (kaç kez, son açılış, ad)
    gecmis: HashMap<String, (u32, i64, String)>,
}
impl Default for Ayar {
    fn default() -> Self {
        Ayar { kisayol: Kisayol::yeni(false, true, false, 0x20), dosyalar: true, web: true, ek: vec![], gecmis: HashMap::new() }
    }
}

#[derive(Clone, PartialEq)]
enum Ne {
    Ac { yol: String, tur: OgeTur },
    Sonuc(String),
    Web(String),
}
#[derive(Clone)]
struct Satir {
    ad: String,
    alt: String,
    ne: Ne,
}

type Simgeler = (Sender<String>, Receiver<(String, Option<ColorImage>)>);

struct Program {
    d: Depo<Ayar>,
    metin: String,
    aranan: Option<String>,
    l: Vec<Satir>,
    secili: usize,
    kaydir: bool,
    kaydi: f32,
    boy: f32,
    odak: bool,
    program: Arc<Vec<Oge>>,
    dosya: Arc<Vec<Oge>>,
    prog_is: Option<Is<Vec<Oge>>>,
    dosya_is: Option<Is<Vec<Oge>>>,
    tarandi: Option<std::time::Instant>,
    simge: HashMap<String, Option<(TextureHandle, bool)>>,
    simge_is: Simgeler,
    kisayollar: Kisayollar,
    kisayol_var: Option<bool>,
    dinliyordu: bool,
    acildi: Arc<AtomicBool>,
    odakliydi: bool,
    klasor_sec: Option<Is<Vec<PathBuf>>>,
}

fn main() {
    kabuk::calistir_bicimli(&BILGI, Bicim { cercevesiz: true, sabit: true }, |k| {
        let acildi = Arc::new(AtomicBool::new(true));
        let (a, c, h) = (acildi.clone(), k.ctx.clone(), k.sahip);
        let kisayollar = Kisayollar::kur(move |_| {
            // Açıkken aynı tuş kapatır.
            if win::gorunur(h) {
                win::gizle(h);
            } else {
                a.store(true, Relaxed);
                win::farenin_ekranina(h, 0.28);
                win::one_getir(h);
                c.request_repaint();
            }
        });
        let (ver, istek) = channel::<String>();
        let (yolla, simge) = channel();
        let c = k.ctx.clone();
        std::thread::spawn(move || {
            while let Ok(y) = istek.recv() {
                let r = menu::simge(&y, 40, false);
                if yolla.send((y, r)).is_err() {
                    return;
                }
                c.request_repaint();
            }
        });
        let mut p = Program {
            d: Depo::ac(k.veri.join("secim.json")),
            metin: String::new(),
            aranan: None,
            l: vec![],
            secili: 0,
            kaydir: false,
            kaydi: 0.0,
            boy: 520.0,
            odak: true,
            program: Arc::default(),
            dosya: Arc::default(),
            prog_is: None,
            dosya_is: None,
            tarandi: None,
            simge: HashMap::new(),
            simge_is: (ver, simge),
            kisayollar,
            kisayol_var: None,
            dinliyordu: false,
            acildi,
            odakliydi: false,
            klasor_sec: None,
        };
        p.kisayol_kur();
        p.tara(k);
        if std::env::var_os("CORSEUS_GIZLI").is_none() {
            win::farenin_ekranina(k.sahip, 0.28);
        }
        p
    });
}

fn simdi() -> i64 {
    corseus_ortak::chrono::Local::now().timestamp()
}
/// "C:\Users\ad\Documents\İşler" → "Documents › İşler"
fn yer(yol: &str) -> String {
    let p = Path::new(yol).parent().unwrap_or(Path::new(""));
    let s: Vec<String> = p.components().rev().take(2).map(|c| c.as_os_str().to_string_lossy().trim_matches('\\').to_string()).filter(|s| !s.is_empty()).collect();
    s.into_iter().rev().collect::<Vec<_>>().join(" › ")
}

impl Program {
    fn kisayol_kur(&mut self) {
        let k = self.d.kisayol;
        self.kisayol_var = Some(self.kisayollar.ayarla(1, Some(k)));
    }
    fn tara(&mut self, k: &Kabuk) {
        self.tarandi = Some(std::time::Instant::now());
        if self.prog_is.is_none() {
            self.prog_is = Some(Is::basla(&k.ctx, |_| arama::programlar()));
        }
        if self.dosya_is.is_none() && self.d.dosyalar {
            let mut kok = arama::klasorler();
            kok.extend(self.d.ek.iter().cloned());
            self.dosya_is = Some(Is::basla(&k.ctx, move |p| arama::tara(&kok, &|| p.durdu())));
        }
        if !self.d.dosyalar {
            self.dosya = Arc::default();
        }
    }
    fn satir(o: &Oge) -> Satir {
        let alt = match o.tur {
            OgeTur::Program => iki("Program", "App").to_string(),
            OgeTur::Ayar => iki("Windows ayarı", "Windows setting").into(),
            _ => yer(&o.yol),
        };
        Satir { ad: o.ad.clone(), alt, ne: Ne::Ac { yol: o.yol.clone(), tur: o.tur } }
    }
    fn ara(&mut self) {
        let a = sade(self.metin.trim());
        if self.aranan.as_ref() == Some(&a) {
            return;
        }
        if self.aranan.as_ref().is_none_or(|e| *e != a) {
            self.secili = 0;
            self.kaydir = true;
        }
        self.l.clear();
        if a.is_empty() {
            // Boşken son ve sık açılanlar.
            let z = simdi();
            let mut g: Vec<(&String, f64)> = self.d.gecmis.iter().map(|(y, v)| (y, v.0 as f64 / (1.0 + (z - v.1).max(0) as f64 / 86400.0 / 7.0))).collect();
            g.sort_by(|a, b| b.1.total_cmp(&a.1));
            for (y, _) in g.into_iter().take(8) {
                if let Some(o) = self.program.iter().chain(self.dosya.iter()).find(|o| o.yol == *y) {
                    self.l.push(Self::satir(o));
                }
            }
        } else {
            if let Some(v) = hesapla(&self.metin) {
                let mut s = kabuk::sayi(v, 8);
                if s.contains([',', '.']) {
                    let o = if corseus_ortak::dil::ingilizce() { '.' } else { ',' };
                    if s.contains(o) {
                        s = s.trim_end_matches('0').trim_end_matches(o).to_string();
                    }
                }
                // Kopyada binlik ayracı olmaz; başka programa sayı diye yapışsın.
                let mut c = format!("{v:.8}").trim_end_matches('0').trim_end_matches('.').to_string();
                if !corseus_ortak::dil::ingilizce() {
                    c = c.replace('.', ",");
                }
                self.l.push(Satir { ad: s, alt: iki("Sonuç · Enter kopyalar", "Result · Enter copies").into(), ne: Ne::Sonuc(c) });
            }
            let sz: Vec<&str> = a.split_whitespace().collect();
            let mut b: Vec<(i32, &Oge)> = self
                .program
                .iter()
                .chain(self.dosya.iter())
                .filter_map(|o| {
                    let p = puan(&sz, &a, &o.sade);
                    if p == 0 {
                        return None;
                    }
                    let ek = match o.tur {
                        OgeTur::Program => 260,
                        OgeTur::Klasor => 40,
                        OgeTur::Ayar => 60,
                        OgeTur::Dosya => 0,
                    };
                    let sik = self.d.gecmis.get(&o.yol).map_or(0, |g| 150 + (g.0.min(20) * 12) as i32);
                    Some((p + ek + sik, o))
                })
                .collect();
            b.sort_by(|x, y| y.0.cmp(&x.0).then(x.1.ad.len().cmp(&y.1.ad.len())).then(x.1.yol.cmp(&y.1.yol)));
            self.l.extend(b.iter().take(40).map(|(_, o)| Self::satir(o)));
            if self.d.web {
                let m = self.metin.trim().to_string();
                self.l.push(Satir { ad: ikif!("İnternette ara: {m}", "Search the web: {m}"), alt: iki("Tarayıcı", "Browser").into(), ne: Ne::Web(m) });
            }
        }
        self.aranan = Some(a);
    }
    fn yenile(&mut self) {
        // Liste değişti; seçim aynı kayıtta kalsın.
        let e = self.l.get(self.secili).map(|s| s.ne.clone());
        self.aranan = None;
        let s = self.secili;
        self.ara();
        self.secili = e.and_then(|e| self.l.iter().position(|s| s.ne == e)).filter(|_| s > 0).unwrap_or(0);
    }
    fn kapat(&mut self, k: &Kabuk) {
        win::gizle(k.sahip);
        self.odakliydi = false;
        self.metin.clear();
        self.aranan = None;
        self.d.simdi();
    }
    fn calistir(&mut self, i: usize, klasorde: bool, k: &mut Kabuk) {
        let Some(s) = self.l.get(i).cloned() else { return };
        match s.ne {
            Ne::Sonuc(m) => {
                k.ctx.copy_text(m);
                // Pano, pencere gizlenmeden önce yazılsın diye kapatma sonraki kareye kalır.
                k.soyle(iki("Sonuç kopyalandı.", "Result copied."));
                return;
            }
            Ne::Web(m) => {
                let mut u = String::from("https://www.google.com/search?q=");
                for b in m.bytes() {
                    if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                        u.push(b as char);
                    } else {
                        u += &format!("%{b:02X}");
                    }
                }
                Self::ac(u);
            }
            Ne::Ac { yol, tur } => {
                if klasorde && matches!(tur, OgeTur::Dosya | OgeTur::Klasor) {
                    dosya::goster(Path::new(&yol));
                } else {
                    if matches!(tur, OgeTur::Dosya | OgeTur::Klasor) && !Path::new(&yol).exists() {
                        k.soyle(iki("Bu dosya artık orada değil.", "This file is no longer there."));
                        self.tara(k);
                        return;
                    }
                    Self::ac(yol.clone());
                    let g = &mut self.d.yaz().gecmis;
                    let e = g.entry(yol).or_insert((0, 0, s.ad));
                    e.0 += 1;
                    e.1 = simdi();
                    if g.len() > 300 {
                        if let Some(y) = g.iter().min_by_key(|(_, v)| v.1).map(|(y, _)| y.clone()) {
                            g.remove(&y);
                        }
                    }
                }
            }
        }
        self.kapat(k);
    }
    /// Windows'un açması uzun sürebilir; pencere beklemeden kapanır.
    fn ac(y: String) {
        win::one_izin();
        std::thread::spawn(move || dosya::ac(Path::new(&y)));
    }
    fn simge_ciz(&mut self, ui: &Ui, r: Rect, ne: &Ne) {
        let y = match ne {
            Ne::Ac { yol, tur } if *tur != OgeTur::Ayar => yol,
            _ => {
                let s = match ne {
                    Ne::Sonuc(_) => "=",
                    Ne::Web(_) => "@",
                    _ => ikon::AYAR,
                };
                ui.painter().rect_filled(r, 7.0, ton::kart2());
                let f = if matches!(ne, Ne::Ac { .. }) { tema::simge_yazi(17.0) } else { kalin(17.0) };
                ui.painter().text(r.center(), Align2::CENTER_CENTER, s, f, ton::yazi());
                return;
            }
        };
        if !self.simge.contains_key(y) {
            if self.simge.len() > 400 {
                self.simge.clear();
            }
            self.simge.insert(y.clone(), None);
            let _ = self.simge_is.0.send(y.clone());
        }
        if let Some(Some((t, beyaz))) = self.simge.get(y) {
            let mut r = r;
            if *beyaz {
                // Bembeyaz simge açık zeminde kaybolmasın.
                ui.painter().rect_filled(r, 7.0, Color32::from_rgb(120, 126, 142));
                r = r.shrink(4.0);
            }
            ui.painter().image(t.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
    }
}

impl Uygulama for Program {
    fn her_kare(&mut self, k: &mut Kabuk) {
        self.d.tik(&k.ctx);
        if let Some(l) = bitti(&mut self.prog_is, &k.ctx) {
            self.program = Arc::new(l);
            self.yenile();
        }
        if let Some(l) = bitti(&mut self.dosya_is, &k.ctx) {
            self.dosya = Arc::new(l);
            self.yenile();
        }
        while let Ok((y, r)) = self.simge_is.1.try_recv() {
            let t = r.map(|r| {
                let d: Vec<u32> = r.pixels.iter().filter(|p| p.a() > 128).map(|p| p.r().min(p.g()).min(p.b()) as u32).collect();
                let beyaz = d.len() > 40 && d.iter().sum::<u32>() / d.len() as u32 > 230;
                (k.ctx.load_texture(&y, r, egui::TextureOptions::LINEAR), beyaz)
            });
            self.simge.insert(y, t);
        }
        if let Some(v) = bitti(&mut self.klasor_sec, &k.ctx) {
            for y in v {
                if !self.d.ek.contains(&y) {
                    self.d.yaz().ek.push(y);
                }
            }
            self.dosya_is = None;
            self.tara(k);
        }
        if self.acildi.swap(false, Relaxed) {
            self.metin.clear();
            self.aranan = None;
            self.odak = true;
            self.odakliydi = false;
            k.ayarlar_acik = false;
            if self.tarandi.is_none_or(|t| t.elapsed().as_secs() > 60) {
                self.tara(k);
            }
        }
        // Kısayol seçilirken eski kısayol araya girmesin.
        let dinliyor = tus::dinliyor(&k.ctx);
        if dinliyor != self.dinliyordu {
            self.dinliyordu = dinliyor;
            if dinliyor {
                self.kisayollar.ayarla(1, None);
            } else {
                self.kisayol_kur();
                if self.kisayol_var == Some(false) {
                    k.soyle(iki("Bu kısayolu başka bir program kullanıyor, başkasını seç.", "Another program uses this shortcut, pick another one."));
                }
            }
        }
        // Pencere sonuç sayısına göre uzar, kısalır.
        let boy = if k.ayarlar_acik || k.soru_acik() || self.klasor_sec.is_some() { 520.0 } else if self.l.is_empty() { 220.0 } else { 122.0 + 48.0 * (self.l.len().min(8) as f32) };
        if boy != self.boy || (k.ctx.screen_rect().height() - boy).abs() > 1.0 {
            self.boy = boy;
            k.ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(720.0, boy)));
        }
        // Başka yere tıklanınca kapanır.
        let odak = k.ctx.input(|i| i.focused);
        if self.odakliydi && !odak && self.klasor_sec.is_none() && !k.soru_acik() && std::env::var_os("HIZLIBASLATICI_ACIK_KAL").is_none() {
            self.kapat(k);
        }
        self.odakliydi = odak;
        if !k.soru_acik() {
            let (asagi, yukari, tamam, klasorde, kapat) = k.ctx.input_mut(|i| {
                (
                    i.consume_key(Modifiers::NONE, Key::ArrowDown),
                    i.consume_key(Modifiers::NONE, Key::ArrowUp),
                    i.consume_key(Modifiers::NONE, Key::Enter),
                    i.consume_key(Modifiers::COMMAND, Key::Enter),
                    i.consume_key(Modifiers::NONE, Key::Escape),
                )
            });
            let n = self.l.len();
            if n > 0 && (asagi || yukari) {
                self.secili = if asagi { (self.secili + 1) % n } else { (self.secili + n - 1) % n };
                self.kaydir = true;
            }
            if tamam || klasorde {
                self.ara();
                self.calistir(self.secili, klasorde, k);
            }
            if kapat {
                if self.metin.is_empty() {
                    self.kapat(k);
                } else {
                    self.metin.clear();
                }
            }
        }
    }
    fn ciz(&mut self, ui: &mut Ui, k: &mut Kabuk) {
        let r = ui.max_rect();
        ui.painter().rect_stroke(r.shrink(0.5), 0.0, Stroke::new(1.0_f32, ton::kenar()));
        let ust = Rect::from_min_size(r.min + vec2(22.0, 14.0), vec2(r.width() - 76.0, 48.0));
        let c = ui.allocate_new_ui(UiBuilder::new().max_rect(ust), |ui| {
            ui.add_sized(
                ust.size(),
                egui::TextEdit::singleline(&mut self.metin)
                    .id(Id::new("arama"))
                    .frame(false)
                    .font(FontSelection::FontId(yazi(25.0)))
                    .vertical_align(egui::Align::Center)
                    .hint_text(RichText::new(iki("Program, dosya ya da işlem yaz", "Type an app, a file or a sum")).color(ton::sonuk())),
            )
        });
        c.inner.widget_info(|| WidgetInfo::labeled(WidgetType::TextEdit, true, iki("Ara", "Search")));
        if self.odak || (!k.soru_acik() && !c.inner.has_focus()) {
            c.inner.request_focus();
            self.odak = false;
        }
        ui.allocate_new_ui(UiBuilder::new().max_rect(Rect::from_min_size(pos2(r.right() - 50.0, r.top() + 20.0), vec2(36.0, 36.0))), |ui| k.ayar_dugmesi(ui, 34.0));
        ui.painter().hline(r.left() + 22.0..=r.right() - 22.0, r.top() + 66.0, Stroke::new(2.0_f32, ton::bakir()));
        self.ara();

        let orta = Rect::from_min_max(pos2(r.left() + 12.0, r.top() + 76.0), pos2(r.right() - 6.0, r.bottom() - 38.0));
        let mut ac = None;
        if self.l.is_empty() {
            let (a, m) = if self.metin.trim().is_empty() {
                let t = self.d.kisayol.adi();
                (iki("Yazmaya başla", "Start typing").to_string(), ikif!("Nerede olursan ol {t} ile açılır. Sık açtıkların burada durur.", "Press {t} anywhere to open it. Things you open often stay here."))
            } else {
                (iki("Bulunamadı", "Nothing found").into(), iki("Başka bir sözcük dene.", "Try another word.").into())
            };
            ui.painter().text(orta.center() - vec2(0.0, 16.0), Align2::CENTER_CENTER, a, kalin(20.0), ton::yazi());
            ui.painter().text(orta.center() + vec2(0.0, 14.0), Align2::CENTER_CENTER, m, yazi(14.5), ton::sonuk());
        }
        ui.allocate_new_ui(UiBuilder::new().max_rect(orta), |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut s = ScrollArea::vertical().id_salt("liste").auto_shrink([false, false]);
            if std::mem::take(&mut self.kaydir) {
                // Seçili satır görünür kalsın.
                let y = self.secili as f32 * 48.0;
                let o = self.kaydi.clamp((y + 48.0 - orta.height()).max(0.0), y);
                s = s.vertical_scroll_offset(o);
            }
            let s = s.show_rows(ui, 48.0, self.l.len(), |ui, ar| {
                for i in ar {
                    let s = self.l[i].clone();
                    let (q, c) = ui.allocate_exact_size(vec2(ui.available_width() - 8.0, 48.0), Sense::click());
                    let sec = i == self.secili;
                    c.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, sec, &s.ad));
                    if sec {
                        ui.painter().rect_filled(q.shrink2(vec2(0.0, 1.0)), 8.0, ton::bakir());
                    } else if c.hovered() {
                        ui.painter().rect_filled(q.shrink2(vec2(0.0, 1.0)), 8.0, ton::kart2());
                    }
                    self.simge_ciz(ui, Rect::from_center_size(pos2(q.left() + 28.0, q.center().y), vec2(32.0, 32.0)), &s.ne);
                    let (y, a) = if sec { (ton::ustunde(ton::bakir()), ton::ustunde(ton::bakir()).gamma_multiply(0.88)) } else { (ton::yazi(), ton::sonuk()) };
                    let alt = ui.painter().layout(s.alt.clone(), yazi(13.0), a, 230.0);
                    let alt_en = alt.size().x.min(230.0);
                    let mut is = egui::text::LayoutJob::simple_singleline(s.ad.clone(), kalin(15.5), y);
                    is.wrap = egui::text::TextWrapping::truncate_at_width(q.width() - 82.0 - alt_en);
                    let g = ui.painter().layout_job(is);
                    ui.painter().galley(pos2(q.left() + 56.0, q.center().y - g.size().y / 2.0), g, y);
                    ui.painter().galley(pos2(q.right() - 14.0 - alt_en, q.center().y - alt.size().y / 2.0), alt, a);
                    if c.clicked() {
                        ac = Some((i, ui.input(|i| i.modifiers.ctrl)));
                    }
                }
            });
            self.kaydi = s.state.offset.y;
        });
        let alt = pos2(r.left() + 22.0, r.bottom() - 19.0);
        ui.painter().hline(r.x_range(), r.bottom() - 37.0, Stroke::new(1.0_f32, ton::kenar()));
        let m = match self.l.get(self.secili).map(|s| &s.ne) {
            Some(Ne::Ac { tur: OgeTur::Dosya | OgeTur::Klasor, .. }) => iki("Enter: aç     Ctrl + Enter: bulunduğu klasörü aç     Esc: kapat", "Enter: open     Ctrl + Enter: show in folder     Esc: close"),
            Some(Ne::Sonuc(_)) => iki("Enter: kopyala     Esc: kapat", "Enter: copy     Esc: close"),
            Some(_) => iki("Enter: aç     Esc: kapat", "Enter: open     Esc: close"),
            None => iki("Esc: kapat", "Esc: close"),
        };
        ui.painter().text(alt, Align2::LEFT_CENTER, m, yazi(13.0), ton::sonuk());
        if self.dosya_is.is_some() || self.prog_is.is_some() {
            ui.painter().text(pos2(r.right() - 22.0, alt.y), Align2::RIGHT_CENTER, iki("Dosyalar okunuyor…", "Reading files…"), yazi(13.0), ton::sonuk());
        }
        if let Some((i, klasorde)) = ac {
            self.secili = i;
            self.calistir(i, klasorde, k);
        }
    }
    fn ayarlar(&mut self, ui: &mut Ui, k: &mut Kabuk) {
        let v = self.d.kisayol;
        if let Some(y) = tus::satir(ui, iki("Açma kısayolu", "Open shortcut"), iki("Her programın içindeyken çalışır.", "Works inside every program."), v) {
            self.d.yaz().kisayol = y;
        }
        let mut a = self.d.dosyalar;
        if kabuk::satir_anahtar(ui, &mut a, iki("Dosyalarda da ara", "Search files too"), iki("Masaüstü, Belgeler, İndirilenler, Resimler, Videolar ve Müzik.", "Desktop, Documents, Downloads, Pictures, Videos and Music.")) {
            self.d.yaz().dosyalar = a;
            self.tara(k);
            self.aranan = None;
        }
        if a {
            let mut sil = None;
            for (i, y) in self.d.ek.iter().enumerate() {
                ui.horizontal(|ui| {
                    let en = ui.available_width() - 44.0;
                    ui.allocate_ui_with_layout(vec2(en, 28.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.set_min_width(en);
                        ui.add(egui::Label::new(RichText::new(y.to_string_lossy()).font(yazi(13.5))).truncate());
                    });
                    if tema::ikon_dugme(ui, ikon::KAPAT, &ikif!("{} aranmasın", "Stop searching {}", y.display()), Tur::Sade, 28.0, false).clicked() {
                        sil = Some(i);
                    }
                });
            }
            if let Some(i) = sil {
                self.d.yaz().ek.remove(i);
                self.dosya_is = None;
                self.tara(k);
            }
            ui.add_space(4.0);
            if tema::dugme(ui, ikon::EKLE, iki("Başka klasör ekle", "Add another folder"), Tur::Yan, 34.0, 0.0).clicked() && self.klasor_sec.is_none() {
                self.klasor_sec = Some(k.sec(iki("Aranacak klasör", "Folder to search"), ("", ""), Neyi::Klasor));
            }
        }
        let mut w = self.d.web;
        if kabuk::satir_anahtar(ui, &mut w, iki("İnternette ara satırı", "Web search row"), iki("Yazdığın, yalnız o satırı seçersen tarayıcına gider.", "What you type goes to your browser only if you pick that row.")) {
            self.d.yaz().web = w;
            self.aranan = None;
        }
        ui.add_space(8.0);
        if !self.d.gecmis.is_empty() && tema::dugme(ui, ikon::SIL, iki("Açtıklarımı unut", "Forget what I opened"), Tur::Yan, 34.0, 0.0).clicked() {
            self.d.yaz().gecmis.clear();
            self.aranan = None;
            k.soyle(iki("Sık açılanlar listesi temizlendi.", "The list was cleared."));
        }
    }
    fn dil_degisti(&mut self, k: &mut Kabuk) {
        self.prog_is = None;
        self.tara(k);
    }
    fn birak(&mut self) {
        self.d.simdi();
    }
}
