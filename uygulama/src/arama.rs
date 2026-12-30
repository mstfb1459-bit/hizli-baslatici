//! Aranacakların listesi, sıralama ve küçük hesap makinesi.

use corseus_ortak::{dil::iki, dosya, menu};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tur {
    Program,
    Klasor,
    Dosya,
    Ayar,
}

pub struct Oge {
    pub ad: String,
    /// Aramada karşılaştırılan sade hâli.
    pub sade: String,
    pub yol: String,
    pub tur: Tur,
}

/// Küçük harf ve Türkçe harflerin sade hâli: "ŞİFRE" ile "sifre" aynı bulunur.
pub fn sade(s: &str) -> String {
    s.chars()
        .flat_map(|c| {
            let c = match c {
                'İ' | 'I' | 'ı' | 'î' => 'i',
                'Ş' | 'ş' => 's',
                'Ğ' | 'ğ' => 'g',
                'Ü' | 'ü' | 'û' => 'u',
                'Ö' | 'ö' => 'o',
                'Ç' | 'ç' => 'c',
                'â' | 'Â' => 'a',
                c => c,
            };
            c.to_lowercase()
        })
        .filter(|c| *c != '\u{307}')
        .collect()
}

fn oge(ad: String, yol: String, tur: Tur) -> Oge {
    Oge { sade: sade(&ad), ad, yol, tur }
}

pub fn programlar() -> Vec<Oge> {
    let ham = match std::env::var_os("HIZLIBASLATICI_DENEME") {
        // Deneme: gerçek programlar yerine verilen klasördekiler.
        Some(k) => std::fs::read_dir(Path::new(&k).join("programlar")).into_iter().flatten().flatten().map(|d| (d.path().file_stem().unwrap().to_string_lossy().to_string(), d.path().to_string_lossy().to_string())).collect(),
        None => menu::programlar(),
    };
    let mut l: Vec<Oge> = ham
        .into_iter()
        .filter(|(a, y)| {
            let (s, y) = (sade(a), y.to_lowercase());
            !["uninstall", "kaldir", "readme", "benioku"].iter().any(|k| s.contains(k)) && !y.ends_with(".url") && !y.contains("folder\\http")
        })
        .map(|(a, y)| oge(a, y, Tur::Program))
        .collect();
    for (tr, en, y) in AYARLAR {
        l.push(oge(iki(tr, en).into(), format!("ms-settings:{y}"), Tur::Ayar));
    }
    l
}

const AYARLAR: &[(&str, &str, &str)] = &[
    ("Ekran ayarları", "Display settings", "display"),
    ("Gece ışığı", "Night light", "nightlight"),
    ("Ses ayarları", "Sound settings", "sound"),
    ("Bluetooth ayarları", "Bluetooth settings", "bluetooth"),
    ("Yazıcı ayarları", "Printer settings", "printers"),
    ("Fare ayarları", "Mouse settings", "mousetouchpad"),
    ("Wi-Fi ve internet ayarları", "Wi-Fi and internet settings", "network-status"),
    ("Duvar kâğıdı ayarları", "Wallpaper settings", "personalization-background"),
    ("Tema ve renk ayarları", "Theme and color settings", "colors"),
    ("Program kaldır", "Uninstall a program", "appsfeatures"),
    ("Varsayılan uygulamalar", "Default apps", "defaultapps"),
    ("Depolama alanı", "Storage", "storagesense"),
    ("Windows güncelleme", "Windows Update", "windowsupdate"),
    ("Güç ve uyku ayarları", "Power and sleep settings", "powersleep"),
    ("Tarih ve saat ayarları", "Date and time settings", "dateandtime"),
    ("Dil ve klavye ayarları", "Language and keyboard settings", "regionlanguage"),
];

/// Kullanıcının klasörleri; adları Windows'tan alınır.
pub fn klasorler() -> Vec<PathBuf> {
    if let Some(k) = std::env::var_os("HIZLIBASLATICI_DENEME") {
        return vec![Path::new(&k).join("dosyalar")];
    }
    dosya::kullanici_klasorleri()
}

pub const EN_COK: usize = 150_000;
/// Klasörlerin altındaki dosya ve klasör adları. `dur` true dönünce bırakır.
pub fn tara(kokler: &[PathBuf], dur: &dyn Fn() -> bool) -> Vec<Oge> {
    use std::os::windows::fs::MetadataExt;
    let mut l = vec![];
    // Genişten derine: sınıra gelinirse yüzeydeki dosyalar kaybolmaz.
    let mut sira: std::collections::VecDeque<PathBuf> = kokler.iter().cloned().collect();
    let mut gorulen = std::collections::HashSet::new();
    while let Some(k) = sira.pop_front() {
        if dur() || l.len() >= EN_COK {
            break;
        }
        if !gorulen.insert(k.to_string_lossy().to_lowercase()) {
            continue;
        }
        for d in std::fs::read_dir(&k).into_iter().flatten().flatten() {
            let Ok(m) = d.metadata() else { continue };
            // Gizli, sistem ve bağlantı klasörleri atlanır.
            if m.file_attributes() & 0x406 != 0 {
                continue;
            }
            let ad = d.file_name().to_string_lossy().to_string();
            let klasor = m.is_dir();
            if klasor {
                if ad.starts_with('.') || matches!(ad.as_str(), "node_modules" | "__pycache__" | "target") {
                    continue;
                }
                sira.push_back(d.path());
            }
            l.push(oge(ad, d.path().to_string_lossy().to_string(), if klasor { Tur::Klasor } else { Tur::Dosya }));
        }
    }
    l
}

/// Aranan sözcüklerin adla uyumu; 0 ise uymaz.
pub fn puan(aranan: &[&str], aranan_tam: &str, ad: &str) -> i32 {
    if ad == aranan_tam {
        return 1200;
    }
    if ad.starts_with(aranan_tam) {
        return 1000 - (ad.len() as i32).min(200);
    }
    let bas = |i: usize| i == 0 || !ad.as_bytes()[i - 1].is_ascii_alphanumeric();
    let mut t = 0;
    for a in aranan {
        let mut en = 0;
        for (i, _) in ad.match_indices(a) {
            en = en.max(if bas(i) { 700 } else { 380 });
        }
        if en == 0 {
            // Baş harfler: "vsc" → "visual studio code"
            let h: String = ad.split(|c: char| !c.is_alphanumeric()).filter_map(|s| s.chars().next()).collect();
            if a.len() >= 2 && h.starts_with(a) {
                en = 600;
            }
        }
        if en == 0 {
            return 0;
        }
        t += en;
    }
    (t / aranan.len().max(1) as i32 - (ad.len() as i32 / 2).min(150)).max(1)
}

/// "12*7+3", "(4,5+2)^2", "%18 * 250" gibi işlemler. İşlem yoksa `None`.
pub fn hesapla(s: &str) -> Option<f64> {
    let s: Vec<char> = s.trim().trim_start_matches('=').chars().filter(|c| !c.is_whitespace()).map(|c| match c {
        ',' => '.',
        '×' | 'x' | 'X' => '*',
        '÷' | ':' => '/',
        '−' => '-',
        c => c,
    }).collect();
    if s.len() < 3 || !s.iter().any(|c| c.is_ascii_digit()) || !s.iter().skip(1).any(|c| "+-*/^%".contains(*c)) || s.iter().any(|c| !"0123456789.+-*/^%()".contains(*c)) {
        return None;
    }
    let mut i = 0;
    let v = topla(&s, &mut i, 0)?;
    (i == s.len() && v.is_finite()).then_some(v)
}
fn topla(s: &[char], i: &mut usize, d: u32) -> Option<f64> {
    let mut a = carp(s, i, d)?.0;
    while let Some(c @ ('+' | '-')) = s.get(*i) {
        *i += 1;
        let (b, yuzde) = carp(s, i, d)?;
        // 200 + %10 → 220
        let b = if yuzde { a * b } else { b };
        a = if *c == '+' { a + b } else { a - b };
    }
    Some(a)
}
fn carp(s: &[char], i: &mut usize, d: u32) -> Option<(f64, bool)> {
    let (mut a, mut y) = us(s, i, d)?;
    while let Some(c @ ('*' | '/')) = s.get(*i) {
        *i += 1;
        let b = us(s, i, d)?.0;
        a = if *c == '*' { a * b } else { a / b };
        y = false;
    }
    Some((a, y))
}
fn us(s: &[char], i: &mut usize, d: u32) -> Option<(f64, bool)> {
    if s.get(*i) == Some(&'-') {
        *i += 1;
        let (a, y) = us(s, i, d)?;
        return Some((-a, y));
    }
    let (a, y) = tek(s, i, d)?;
    if s.get(*i) == Some(&'^') {
        *i += 1;
        return Some((a.powf(us(s, i, d)?.0), false));
    }
    Some((a, y))
}
fn tek(s: &[char], i: &mut usize, d: u32) -> Option<(f64, bool)> {
    let on = s.get(*i) == Some(&'%');
    if on {
        *i += 1;
    }
    let a = if s.get(*i) == Some(&'(') {
        if d > 40 {
            return None;
        }
        *i += 1;
        let a = topla(s, i, d + 1)?;
        if s.get(*i) != Some(&')') {
            return None;
        }
        *i += 1;
        a
    } else {
        let b = *i;
        while s.get(*i).is_some_and(|c| c.is_ascii_digit() || *c == '.') {
            *i += 1;
        }
        s[b..*i].iter().collect::<String>().parse().ok()?
    };
    if on {
        return Some((a / 100.0, true));
    }
    if s.get(*i) == Some(&'%') {
        *i += 1;
        return Some((a / 100.0, true));
    }
    Some((a, false))
}

#[cfg(test)]
mod sinama {
    use super::*;
    #[test]
    fn hesap() {
        for (s, v) in [("12*7", 84.0), ("(4,5+0.5)^2", 25.0), ("200+%10", 220.0), ("250*%18", 45.0), ("200-10%", 180.0), ("-3+5", 2.0), ("2^3^2", 512.0), ("10 / 4", 2.5), ("=1+1", 2.0)] {
            assert!((hesapla(s).unwrap() - v).abs() < 1e-9, "{s}");
        }
        for s in ["12", "a+b", "1/0", "2+", "(1+2", "3.4.5+1", "2024", "-5"] {
            assert_eq!(hesapla(s), None, "{s}");
        }
    }
    /// Bu bilgisayarda ne kadar sürüyor; yalnız sayı yazar.
    #[test]
    fn olcu() {
        let z = std::time::Instant::now();
        let p = programlar();
        let a = z.elapsed();
        let d = tara(&klasorler(), &|| false);
        let b = z.elapsed();
        let n = p.iter().chain(&d).filter(|o| puan(&["ra"], "ra", &o.sade) > 0).count();
        println!("program {} ({a:?}), dosya {} ({:?}), arama {:?} {n}", p.len(), d.len(), b - a, z.elapsed() - b);
        let z = std::time::Instant::now();
        let s = p.iter().filter(|o| o.tur == Tur::Program).take(30).filter(|o| menu::simge(&o.yol, 40, false).is_some()).count();
        println!("simge {s}/30 {:?}", z.elapsed());
    }
    #[test]
    fn bulma() {
        let p = |a: &str, ad: &str| { let a = sade(a); puan(&a.split_whitespace().collect::<Vec<_>>(), &a, &sade(ad)) };
        assert!(p("hes", "Hesap Makinesi") > p("hes", "Eski Hesap") && p("hes", "Eski Hesap") > p("hes", "Bahesap"));
        assert!(p("vsc", "Visual Studio Code") > 0 && p("SIFRE", "Şifre Kutusu") > 0 && p("ışık", "Gece ışığı") == 0 && p("isig", "Gece IŞIĞI") > 0);
        assert_eq!(p("xyz", "Hesap"), 0);
        assert!(p("rapor ocak", "2026 Ocak satış raporu.docx") > 0);
    }
}
