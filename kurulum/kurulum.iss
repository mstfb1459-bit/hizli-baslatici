; Hızlı Başlatıcı kurulum programı: ISCC /DKaynak=<release klasörü> kurulum.iss
#define Ad "Hızlı Başlatıcı"
#define Kimlik "3393F924-EEBD-5B59-84B2-6D7A88ED09C0"
#define Exe "HizliBaslatici.exe"
#ifndef Kaynak
  #define Kaynak SourcePath + "..\target\release"
#endif
#define Surum GetStringFileInfo(Kaynak + "\" + Exe, "ProductVersion")
#define Site "https://github.com/mstfb1459-bit/hizli-baslatici"
#ifndef Cikti
  #define Cikti SourcePath + "..\indir"
#endif
#define CiktiAdi "HizliBaslatici-Setup"
#define Simge SourcePath + "logo.ico"
#define Resim SourcePath + "logo.png"
#define YanResim SourcePath + "yan.png"
#define Kilit "Local\Corseus.HizliBaslatici"
#define Veri "{localappdata}\Corseus\HizliBaslatici"

#include "sablon.iss"

[Files]
Source: "{#Kaynak}\{#Exe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "Corseus HizliBaslatici"; Flags: uninsdeletevalue
