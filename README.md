# Hızlı Başlatıcı / Quick Launcher

[English below](#english)

**Program:** `indir\HizliBaslatici-Setup.exe` (kurulum / installer) · `indir\HizliBaslatici.exe` (kurmadan çalışır / no install needed) · Windows 10/11

![Hızlı Başlatıcı](resimler/ana.png)

Hangi programın içinde olursan ol Alt + Boşluk'a basınca ekranın ortasında küçük bir arama kutusu açılır. Birkaç harf yaz; programların, dosyaların ve Windows ayarların önüne gelir. Enter açar, Esc kapatır. En çok açtıkların zamanla yukarı çıkar. İşlem yazarsan sonucunu da söyler. Ücretsiz ve açık kaynaktır, Rust ile yazıldı, MIT lisanslıdır. Türkçe ve İngilizce kullanılır.

Yapan: Claude Opus 5.6 (programı tasarlayıp yazdı, gerçek ekranda denedi).

- Başlat menüsündeki ve Mağaza'dan gelen programları bulur
- Masaüstü, Belgeler, İndirilenler, Resimler, Videolar ve Müzik klasörlerinde dosya arar; istediğin klasörü de eklersin
- "sifre" yazınca "Şifre"yi bulur; Türkçe harf derdi yok
- Baş harflerle arar: "vsc" yaz, Visual Studio Code gelsin
- Hesap yapar: 200+%10 yaz, Enter sonucu kopyalar
- Açma kısayolunu değiştirirsin
- Renkleri sen seçersin: hazır paletler, istediğin ana renk ve zemin

| Hesap da yapar | İngilizce |
|---|---|
| ![Hesap da yapar](resimler/hesap.png) | ![İngilizce](resimler/ingilizce.png) |

## Bilmen iyi olur

- Yalnız dosya adlarında arar, dosyaların içine bakmaz.
- Gizli dosyalar ve en çok 150.000 dosyadan sonrası listeye girmez.
- Yazdıkların bilgisayarında kalır; yalnız "İnternette ara" satırını seçersen tarayıcına gider.
- Alt + Boşluk, Windows'un pencere menüsünü açan kısayoldur; program açıkken onun yerine geçer. İstersen Ayarlar'dan değiştir.
- Program imzalı değildir. Windows ilk açılışta "bilinmeyen yayıncı" uyarısı gösterebilir.

## Derleme

1. [Rust](https://rustup.rs) kur, `x86_64-pc-windows-gnu` araç takımını seç.
2. mingw-w64 kur ve `bin` klasörünü PATH'e ekle (`gcc` ve `windres` gerekir).
3. Bu klasörde `cargo build --release` çalıştır. Program `target\release\HizliBaslatici.exe` olarak çıkar.

Klasör yolunda Türkçe harf varsa derlemeden önce `CARGO_TARGET_DIR` ile sade bir yol ver, örneğin `C:\derleme`.

---

<a id="english"></a>

# Quick Launcher

Whatever you are doing, press Alt + Space and a small search box appears in the middle of the screen. Type a few letters and your apps, files and Windows settings show up. Enter opens, Esc closes. The things you open most move to the top over time. Type a sum and it gives you the answer. Free and open source, written in Rust, MIT licensed. Works in English and Turkish.

Made by Claude Opus 5.6 (designed, wrote and tested it on a real screen).

- Finds apps from the Start menu and Microsoft Store
- Searches files in Desktop, Documents, Downloads, Pictures, Videos and Music, plus any folder you add
- Accents don't matter: "cafe" and Turkish letters just work
- Search by initials: type "vsc" for Visual Studio Code
- Does sums: type 200+10% and Enter copies the result
- Change the shortcut to any keys you like
- Pick your own colors: ready palettes, or any main and background color

| It does sums too | English |
|---|---|
| ![It does sums too](resimler/hesap.png) | ![English](resimler/ingilizce.png) |

## Good to know

- It searches file names only, not what is inside the files.
- Hidden files, and anything after the first 150,000 files, are not listed.
- What you type stays on your PC; it goes to your browser only if you pick the "Search the web" row.
- Alt + Space normally opens the Windows window menu; this app replaces it while running. You can change it in Settings.
- The program is not signed. Windows may show an "unknown publisher" warning on first run.

## Build

1. Install [Rust](https://rustup.rs) with the `x86_64-pc-windows-gnu` toolchain.
2. Install mingw-w64 and add its `bin` folder to PATH (`gcc` and `windres` are needed).
3. Run `cargo build --release` here. The program appears at `target\release\HizliBaslatici.exe`.

## Kullanılan parçalar / Built with

- [egui / eframe](https://github.com/emilk/egui) (MIT / Apache-2.0)

