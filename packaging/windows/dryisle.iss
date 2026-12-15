; SPDX-License-Identifier: GPL-3.0-or-later
; Copyright (C) 2026 zickrian
; Copyright (C) 2026 Jeremi16
;
; Dryisle's setup (plan/07), made from Isle's packaging/windows/isle.iss with Dryisle's own names: its own id in
; Windows' list of installed apps, folder (%LOCALAPPDATA%\Programs\Dryisle), dryisle.exe, Run value "Dryisle", the
; mutex and window class Dryisle runs with (win/mod.rs), so it never closes, updates or uninstalls an Isle beside it.
; For you alone, no administrator; a Start menu entry, Dryisle in Settings -> Apps -> Installed apps, and Dryisle in
; your sign-in's Run list if you want it. Isle's icon and wizard pictures for now.
;
; Over an older Dryisle it updates in place: your settings stay where they are (%APPDATA%\Dryisle), a running
; Dryisle is closed as its own Quit closes it and started again once the new one is in place. Dryisle's own Update
; (built with the `updater` feature) runs it quietly (/VERYSILENT), once its minisign signature checks out.
;
; Built by .github/workflows/dryisle-release.yml:
;   iscc /DVersion=<version> /DSource=<folder with dryisle.exe> dryisle.iss
; with /DIdentity=<Dryisle-identity.msix> only when the release is signed with a code-signing certificate (Windows
; registers no unsigned one; Dryisle has none yet, so its releases go without, and notifications and calendars wait).

#ifndef Version
  #error Pass the version: iscc /DVersion=1.8.0 ...
#endif
#ifndef Source
  #define Source "..\..\target\x86_64-pc-windows-msvc\release"
#endif
; Windows' version fields take four numbers: a test version's 1.9.0-beta.1 is 1.9.0.0.
#if Pos("-", Version) > 0
  #define Numbers Copy(Version, 1, Pos("-", Version) - 1) + ".0"
#else
  #define Numbers Version + ".0"
#endif
; Dryisle's id in Windows' list of installed apps (its own, not Isle's: both can be installed): never changes, so
; each setup finds the one before it.
#define Id "C036453D-10F8-4E28-8B19-923DAD2C84B9"

[Setup]
AppId={{{#Id}}
AppName=Dryisle
AppVersion={#Version}
AppVerName=Dryisle {#Version}
AppPublisher=Jeremi16
AppPublisherURL=https://github.com/Jeremi16/Dryisle
AppSupportURL=https://github.com/Jeremi16/Dryisle/issues
AppUpdatesURL=https://github.com/Jeremi16/Dryisle/releases
AppContact=https://github.com/Jeremi16/Dryisle/issues
AppComments=The island in the Windows taskbar
AppCopyright=Copyright (C) 2026 zickrian, Jeremi16
DefaultDirName={localappdata}\Programs\Dryisle
DisableDirPage=yes
DisableProgramGroupPage=yes
; Nothing to choose before installing but whether Dryisle starts with Windows: that page's Next installs.
DisableReadyPage=yes
PrivilegesRequired=lowest
; x64 only (Dryisle isn't built for Arm yet; Windows on Arm runs it as x64).
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
; Windows 10 from version 2004 (build 19041) and Windows 11; on older Windows, Setup says so ([Messages]) and stops.
MinVersion=10.0.19041
; One setup at a time.
SetupMutex=DryisleSetup.Jeremi16
; Dryisle is closed in PrepareToInstall below, not with AppMutex: its message can't be answered in a quiet update and
; comes before Setup could close Dryisle itself. What still holds a file then (an AI's hook waiting on Dryisle)
; is closed by Windows' Restart Manager, ended if it doesn't close. Dryisle is started again by [Run].
CloseApplications=force
RestartApplications=no
OutputDir=.
OutputBaseFilename=dryisle-{#Version}-windows-x64-setup
Compression=lzma2/ultra64
LZMAUseSeparateProcess=yes
LZMADictionarySize=65536
SolidCompression=yes
; Windows 11's look, light or dark as Windows is.
WizardStyle=modern dynamic
; Isle's logo (Dryisle has none of its own yet) at each scale Windows draws the wizard at (icons.py draws them).
WizardSmallImageFile=wizard\small-58.png,wizard\small-77.png,wizard\small-97.png,wizard\small-116.png,wizard\small-124.png,wizard\small-143.png,wizard\small-159.png
WizardImageFile=wizard\large-202.png,wizard\large-269.png,wizard\large-336.png,wizard\large-403.png,wizard\large-430.png,wizard\large-498.png,wizard\large-534.png
SetupIconFile=isle.ico
; Settings → Apps → Installed apps: Dryisle, its icon, Jeremi16, the version; its size Setup works out itself.
UninstallDisplayName=Dryisle
UninstallDisplayIcon={app}\dryisle.exe
; The GPL asks no one to accept it to use Dryisle: shown, with no "I accept" to click.
InfoBeforeFile=..\..\LICENSE
; The setup's own Properties → Details.
VersionInfoVersion={#Numbers}
VersionInfoProductVersion={#Numbers}
VersionInfoTextVersion={#Version}
VersionInfoProductTextVersion={#Version}
VersionInfoCompany=Jeremi16
VersionInfoCopyright=Copyright (C) 2026 zickrian, Jeremi16
VersionInfoDescription=Dryisle Setup
VersionInfoProductName=Dryisle
#ifdef Sign
; The release's signature (.github/workflows/dryisle-release.yml): on the uninstaller as on the setup.
SignTool=dryisle
#endif

[Messages]
WinVersionTooLowError=Dryisle needs Windows 10 (version 2004 or newer) or Windows 11.
WizardInfoBefore=License
InfoBeforeLabel=Dryisle is free software: you may use, share and change it under the GNU General Public License, version 3 or later.
InfoBeforeClickLabel=There is nothing to accept. Click Next to go on.

[Tasks]
; On by default: Dryisle is part of the desktop (GNOME's starts with GNOME), and a Windows tray app is expected to be
; there after a restart. Asked on the first install only: later, Dryisle's own "Start with Windows" (its icon's menu,
; Settings) is yours, and an update never changes it.
Name: "startup"; Description: "Start Dryisle when you sign in to Windows"; Check: IsFirstInstall

[Files]
Source: "{#Source}\dryisle.exe"; DestDir: "{app}"; Flags: ignoreversion
#ifdef Identity
; A signed release's identity package, and its pictures: its files are Dryisle's folder's (Windows shows them in its
; privacy settings).
Source: "{#Identity}"; DestDir: "{app}"; DestName: "Dryisle-identity.msix"; Flags: ignoreversion
Source: "identity\Assets\*.png"; DestDir: "{app}\Assets"; Flags: ignoreversion
#endif
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
; The notices of what dryisle.exe carries of others': the icons (Hairline Icons, the calendar's and the sparkle's
; Lucide shapes) and the assistant's face (bloub's expressions, open-bot-avatar's objects).
Source: "..\..\gnome-extension\NOTICE-hairline-icons.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\gnome-extension\NOTICE-lucide.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\gnome-extension\NOTICE-bloub.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\gnome-extension\NOTICE-open-bot-avatar.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\Dryisle"; Filename: "{app}\dryisle.exe"; Comment: "The island in the Windows taskbar"

[Registry]
; As Dryisle's own "Start with Windows" sets it.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Dryisle"; ValueData: """{app}\dryisle.exe"""; Tasks: startup; Flags: uninsdeletevalue
; Turned off in Task Manager's Startup apps by an earlier install: on again, as just asked.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"; ValueType: none; ValueName: "Dryisle"; Tasks: startup; Flags: deletevalue dontcreatekey

[Run]
; Installed by hand: offered, on. Installed quietly (Dryisle's own Update, winget): started again only if a Dryisle was
; running, as it was closed for the install.
Filename: "{app}\dryisle.exe"; Description: "Start Dryisle"; Flags: nowait postinstall skipifsilent runasoriginaluser
Filename: "{app}\dryisle.exe"; Flags: nowait runasoriginaluser; Check: StartsQuietly

[UninstallRun]
; Dryisle closed first (CurUninstallStepChanged). Its identity package taken away while its folder is still there.
Filename: "{app}\dryisle.exe"; Parameters: "--forget-identity"; Flags: runhidden waituntilterminated; RunOnceId: "ForgetIdentity"
; Its hooks taken out of Claude Code's and Codex's settings, so they never call a Dryisle that is gone.
Filename: "{app}\dryisle.exe"; Parameters: "--unhook-all"; Flags: runhidden waituntilterminated; RunOnceId: "Unhook"

[UninstallDelete]
; Setups Dryisle downloaded to update itself: nothing of yours.
Type: filesandordirs; Name: "{localappdata}\Dryisle\updates"
Type: dirifempty; Name: "{localappdata}\Dryisle"
Type: dirifempty; Name: "{app}"

[Code]
const
  { The running Dryisle holds this from its start to its end (win/mod.rs), and its island is a window of this class. }
  DryisleMutex = 'Local\Dryisle.Jeremi16';
  DryisleWindow = 'DryisleIsland';
  WM_CLOSE = $0010;
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  ApprovedKey = 'Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run';
  UninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{{#Id}}_is1';

var
  { Whether a Dryisle was running when Setup closed it, and whether the install went through. }
  DryisleWasRunning: Boolean;
  Installed: Boolean;

function GetWindowThreadProcessId(Wnd: HWND; var ProcessId: DWORD): DWORD;
  external 'GetWindowThreadProcessId@user32.dll stdcall';

{ Whether Dryisle isn't installed yet (not an update, nor a reinstall). }
function IsFirstInstall(): Boolean;
begin
  Result := not RegKeyExists(HKEY_CURRENT_USER, UninstallKey);
end;

{ Whether to start Dryisle after a quiet install: only if one was running. }
function StartsQuietly(): Boolean;
begin
  Result := WizardSilent and DryisleWasRunning;
end;

{ The next number of a version ("1.10.0"), taken off its front; 0 when there is none. }
function NextNumber(var Rest: String): Integer;
var
  Dot: Integer;
begin
  Dot := Pos('.', Rest);
  if Dot = 0 then
  begin
    Result := StrToIntDef(Rest, 0);
    Rest := '';
  end
  else
  begin
    Result := StrToIntDef(Copy(Rest, 1, Dot - 1), 0);
    Rest := Copy(Rest, Dot + 1, Length(Rest));
  end;
end;

{ 1 when version A is newer than B, -1 when older, 0 when the same, number by number (a test version's
  "-beta.1" left out). }
function CompareVersions(A, B: String): Integer;
var
  I, X, Y: Integer;
begin
  if Pos('-', A) > 0 then
    A := Copy(A, 1, Pos('-', A) - 1);
  if Pos('-', B) > 0 then
    B := Copy(B, 1, Pos('-', B) - 1);
  Result := 0;
  for I := 1 to 4 do
  begin
    X := NextNumber(A);
    Y := NextNumber(B);
    if X <> Y then
    begin
      if X > Y then
        Result := 1
      else
        Result := -1;
      Exit;
    end;
  end;
end;

{ An older setup run by hand over a newer Dryisle asks first. Run quietly (winget asked for that version), it goes on. }
function InitializeSetup(): Boolean;
var
  Current: String;
begin
  Result := True;
  if not WizardSilent and RegQueryStringValue(HKEY_CURRENT_USER, UninstallKey, 'DisplayVersion', Current) and
    (CompareVersions(Current, '{#Version}') > 0) then
    Result := SuppressibleMsgBox('Dryisle ' + Current + ' is installed, which is newer than this setup''s ' +
      '{#Version}. Put Dryisle {#Version} in its place?', mbConfirmation, MB_YESNO or MB_DEFBUTTON2, IDNO) = IDYES;
end;

{ Whether a Dryisle runs in this session: it holds its mutex from its start to its end. }
function DryisleRuns(): Boolean;
begin
  Result := CheckForMutexes(DryisleMutex);
end;

{ Waits up to Millis for Dryisle to be gone; whether it is. }
function DryisleGone(Millis: Integer): Boolean;
var
  Waited: Integer;
begin
  Waited := 0;
  while DryisleRuns() and (Waited < Millis) do
  begin
    Sleep(100);
    Waited := Waited + 100;
  end;
  Result := not DryisleRuns();
end;

{ Closes a running Dryisle, from wherever it runs: as its own Quit does (its window closed, so it puts everything away
  and takes its icon out of the notification area), and ended as Task Manager ends it only if it doesn't answer in
  ten seconds. Whether it is gone. }
function CloseDryisle(): Boolean;
var
  Wnd: HWND;
  Pid: DWORD;
  Code: Integer;
begin
  Result := True;
  if not DryisleRuns() then
    Exit;
  Wnd := FindWindowByClassName(DryisleWindow);
  if Wnd <> 0 then
  begin
    Log('Closing the running Dryisle.');
    PostMessage(Wnd, WM_CLOSE, 0, 0);
    if DryisleGone(10000) then
      Exit;
    Wnd := FindWindowByClassName(DryisleWindow);
    Pid := 0;
    if (Wnd <> 0) and (GetWindowThreadProcessId(Wnd, Pid) <> 0) and (Pid <> 0) then
    begin
      Log('Dryisle did not close: ending it.');
      Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /PID ' + IntToStr(Pid), '', SW_HIDE, ewWaitUntilTerminated, Code);
    end;
    { Its window gone, it is ending, and an ending process can't be ended sooner: Isle 1.8.2 (which Dryisle comes
      from), once its assistant had been opened, took 7 to 28 s to end on a busy PC. Waited for, rather than the
      update given up. }
    Result := DryisleGone(60000);
    Exit;
  end;
  { Starting (its window not made yet): a moment more. }
  Result := DryisleGone(5000);
end;

{ Called once you click Install, before Windows is asked which programs hold Dryisle's files. }
function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  DryisleWasRunning := DryisleRuns();
  if not CloseDryisle() then
    Result := 'Dryisle is still running. Quit it from its icon in the notification area (Quit Dryisle), then run ' +
      'Setup again.';
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
    Installed := True;
end;

{ An install that didn't go through after Dryisle was closed for it: the Dryisle in place started again, as it was. }
procedure DeinitializeSetup();
var
  Code: Integer;
begin
  // Nested: the app's folder is known only once Setup got as far as closing Dryisle.
  if DryisleWasRunning and not Installed then
    if FileExists(ExpandConstant('{app}\dryisle.exe')) then
      ExecAsOriginalUser(ExpandConstant('{app}\dryisle.exe'), '', '', SW_SHOWNORMAL, ewNoWait, Code);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Code: Integer;
  Command: String;
begin
  if CurUninstallStep = usUninstall then
  begin
    { Dryisle closed before its files go; one that can't be closed is ended, as the uninstall can't wait for it. }
    if not CloseDryisle() then
      Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM dryisle.exe', '', SW_HIDE, ewWaitUntilTerminated, Code);
  end
  else if CurUninstallStep = usPostUninstall then
  begin
    { Dryisle's own Run entry (its "Start with Windows"), when it starts this Dryisle, and Task Manager's record of it. }
    if RegQueryStringValue(HKEY_CURRENT_USER, RunKey, 'Dryisle', Command) and
      (Pos(Lowercase(ExpandConstant('{app}\dryisle.exe')), Lowercase(Command)) > 0) then
      RegDeleteValue(HKEY_CURRENT_USER, RunKey, 'Dryisle');
    if not RegValueExists(HKEY_CURRENT_USER, RunKey, 'Dryisle') then
      RegDeleteValue(HKEY_CURRENT_USER, ApprovedKey, 'Dryisle');
    { Kept unless you say otherwise (and always when uninstalled quietly): installed again, Dryisle is as it was. }
    if SuppressibleMsgBox('Remove your Dryisle settings, reminders and events, and what Dryisle keeps on this computer ' +
      '(clipboard history, lyrics) too?' + #13#10#13#10 + 'Choose No to find them as they were ' +
      'if you install Dryisle again.', mbConfirmation, MB_YESNO or MB_DEFBUTTON2, IDNO) = IDYES then
    begin
      DelTree(ExpandConstant('{userappdata}\Dryisle'), True, True, True);
      DelTree(ExpandConstant('{localappdata}\Dryisle'), True, True, True);
    end;
  end;
end;
