#define MyAppName "TopHop"
#define MyAppVersion "2.1.0"
#define MyAppPublisher "Behrouz Rouzbehani"
#define MyAppExeName "TopHop.exe"
#define MyLegacyDir "D:\vs-code\VideoProjects\WindowSwitcher\WindowSwitcher"
#define MyRustExe "D:\vs-code\VideoProjects\WindowSwitcher\WindowSwitcherRust\target\release\TopHop.exe"

[Setup]
AppId={{7E4A2D19-5B8C-4F31-9A2E-6C1D8B4E90F2}
AppMutex=TopHop_SingleInstance_7E4A2D19
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\{#MyAppName}
UsePreviousAppDir=no
DisableProgramGroupPage=yes
OutputDir={#MyLegacyDir}\Output_Setup
OutputBaseFilename=TopHop_Setup
SetupIconFile={#MyLegacyDir}\app.ico
UninstallDisplayIcon={app}\app.ico
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=force
ChangesAssociations=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "startup"; Description: "Run automatically in system tray when Windows starts"; GroupDescription: "Startup settings:"
Name: "desktopicon"; Description: "Create a &desktop shortcut"; GroupDescription: "Additional shortcuts:"; Flags: unchecked

[InstallDelete]
Type: files; Name: "{userstartup}\Window Switcher.lnk"
Type: files; Name: "{autoprograms}\Window Switcher.lnk"
Type: filesandordirs; Name: "{autoprograms}\Window Switcher"

[UninstallDelete]
Type: filesandordirs; Name: "{userappdata}\TopHop"

[Files]
Source: "{#MyRustExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#MyLegacyDir}\app.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\app.ico"; AppUserModelID: "Brouzb.TopHop"; Comment: "Switch pinned windows, float on top, and center open windows"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\app.ico"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "{#MyAppName}"; ValueData: """{app}\{#MyAppExeName}"" --silent"; Flags: uninsdeletevalue; Tasks: startup
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{#MyAppExeName}"; ValueType: string; ValueName: ""; ValueData: "{app}\{#MyAppExeName}"; Flags: uninsdeletekey
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{#MyAppExeName}"; ValueType: string; ValueName: "Path"; ValueData: "{app}"; Flags: uninsdeletekey

[Run]
Filename: "{app}\{#MyAppExeName}"; Parameters: "--silent"; Description: "Start {#MyAppName} quietly in system tray"; Flags: nowait postinstall skipifsilent