[Setup]
AppId=SaTzCore.Desktop
AppName=SaTzCore
AppVersion=0.9.0-private.1
DefaultDirName={localappdata}\Programs\SaTzCore
DefaultGroupName=SaTzCore
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=SaTzCore-Setup
Compression=lzma2/fast
SolidCompression=yes
UninstallDisplayIcon={app}\SaTzCore.exe
WizardStyle=modern
[Files]
Source: "..\target\release\satzcore.exe"; DestDir: "{app}"; DestName: "SaTzCore.exe"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{group}\SaTzCore"; Filename: "{app}\SaTzCore.exe"
Name: "{autodesktop}\SaTzCore"; Filename: "{app}\SaTzCore.exe"
