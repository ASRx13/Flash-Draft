#ifndef AppVersion
  #error Run build.ps1 -Installer to supply the version and paths
#endif

[Setup]
AppId={{9149A687-B8ED-4DFA-A92E-488F2A33BBA1}
AppName=Flash Draft
AppVersion={#AppVersion}
AppVerName=Flash Draft {#AppVersion}
AppPublisher=Flash Draft
AppPublisherURL=https://github.com/ASRx13/Flash-Draft
AppSupportURL=https://github.com/ASRx13/Flash-Draft/issues
AppUpdatesURL=https://github.com/ASRx13/Flash-Draft/releases
VersionInfoVersion={#AppVersion}.0
VersionInfoProductName=Flash Draft
VersionInfoDescription=Flash Draft Setup
DefaultDirName={localappdata}\Programs\Flash Draft
DefaultGroupName=Flash Draft
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
WizardStyle=modern
DisableWelcomePage=no
DisableDirPage=no
DisableProgramGroupPage=yes
AllowNoIcons=yes
SetupIconFile={#Badge}
UninstallDisplayIcon={app}\Flash Draft.exe
LicenseFile=..\LICENSE
OutputDir={#Package}
OutputBaseFilename=Flash-Draft-{#AppVersion}-Setup-x64
Compression=lzma2
SolidCompression=yes
ChangesAssociations=yes
CloseApplications=no
RestartApplications=no
SetupLogging=yes

[Messages]
WelcomeLabel1=Welcome to Flash Draft
WelcomeLabel2=Install Flash Draft {#AppVersion} for your Windows account.%n%nSave your work and close Flash Draft before continuing. Existing projects, preferences and backups stay in place.

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Shortcuts"; Flags: unchecked
Name: "associate"; Description: "Register Flash Draft for .flash projects"; GroupDescription: "File types"; Flags: unchecked

[Files]
Source: "{#Package}\Flash Draft.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\docs\screenshots\Editor.png"; DestDir: "{app}\docs\screenshots"; Flags: ignoreversion
Source: "..\docs\screenshots\Beats.png"; DestDir: "{app}\docs\screenshots"; Flags: ignoreversion
Source: "..\docs\screenshots\Collaborate.png"; DestDir: "{app}\docs\screenshots"; Flags: ignoreversion
Source: "..\assets\Lightning Pencil F Badge.png"; DestDir: "{app}\assets"; Flags: ignoreversion
Source: "..\docs\ROADMAP.md"; DestDir: "{app}\docs"; Flags: ignoreversion
Source: "..\docs\FEATURE-MATRIX.md"; DestDir: "{app}\docs"; Flags: ignoreversion
Source: "..\docs\RELEASE.md"; DestDir: "{app}\docs"; Flags: ignoreversion

[Icons]
Name: "{group}\Flash Draft"; Filename: "{app}\Flash Draft.exe"
Name: "{userdesktop}\Flash Draft"; Filename: "{app}\Flash Draft.exe"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Classes\.flash\OpenWithProgids"; ValueType: string; ValueName: "FlashDraft.Project"; ValueData: ""; Flags: uninsdeletevalue; Tasks: associate
Root: HKCU; Subkey: "Software\Classes\FlashDraft.Project"; ValueType: string; ValueData: "Flash Draft screenplay"; Flags: uninsdeletekey; Tasks: associate
Root: HKCU; Subkey: "Software\Classes\FlashDraft.Project\DefaultIcon"; ValueType: string; ValueData: """{app}\Flash Draft.exe"",0"; Tasks: associate
Root: HKCU; Subkey: "Software\Classes\FlashDraft.Project\shell\open\command"; ValueType: string; ValueData: """{app}\Flash Draft.exe"" ""%1"""; Tasks: associate

[Run]
Filename: "{app}\Flash Draft.exe"; Description: "Launch Flash Draft"; Flags: nowait postinstall skipifsilent
