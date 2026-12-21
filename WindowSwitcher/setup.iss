#define MyAppName "Window Switcher"
#define MyAppVersion "1.1.0"
#define MyAppPublisher "Window Switcher"
#define MyAppExeName "WindowSwitcher.exe"
#define MyProjectDir "D:\vs-code\VideoProjects\WindowSwitcher\WindowSwitcher"

[Setup]
AppId={{94F6C174-883A-4E92-A62E-0C9A52A03D51}
AppMutex=WindowSwitcher_SingleInstance_94F6C174
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\{#MyAppName}
DisableProgramGroupPage=yes
OutputDir={#MyProjectDir}\Output_Setup
OutputBaseFilename=WindowSwitcher_Setup
SetupIconFile={#MyProjectDir}\app.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesInstallIn64BitMode=x64
CloseApplications=force

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; GroupDescription: "Additional shortcuts:"
Name: "startup"; Description: "Run automatically when Windows starts"; GroupDescription: "Startup settings:"

[InstallDelete]
Type: files; Name: "{userstartup}\{#MyAppName}.lnk"

[Files]
Source: "D:\vs-code\VideoProjects\WindowSwitcher\WindowSwitcher\bin\Release\net8.0-windows\publish\win-x64\WindowSwitcher.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "{#MyAppName}"; ValueData: """{app}\{#MyAppExeName}"" --silent"; Flags: uninsdeletevalue; Tasks: startup

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch {#MyAppName}"; Flags: nowait postinstall skipifsilent