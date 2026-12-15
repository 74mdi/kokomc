; kokomc Windows installer, themed to match the app (dark, Paper Mono accent).
; Built by CI: makensis /DVERSION=0.0.1 packaging/windows/installer.nsi
!include "MUI2.nsh"

!ifndef VERSION
; No fallback: a hand-built installer used to call itself 0.0.1. The build passes the version
; it read from Cargo.toml, and a build without one is a mistake worth stopping for.
!error "pass /DVERSION=<version> (the release build reads it from Cargo.toml)"
!endif

Name "kokomc"
OutFile "kokomc-${VERSION}-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\kokomc"
InstallDirRegKey HKCU "Software\kokomc" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma

; theme: app dark background, accent text (matches ui/tokens.slint)
!define MUI_ICON "..\..\assets\icon.ico"
!define MUI_UNICON "..\..\assets\icon.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "welcome.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "welcome.bmp"
!define MUI_ABORTWARNING

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\..\LICENSE"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section "kokomc" SecMain
    SetOutPath "$INSTDIR"
    File "..\..\kokomc.exe"
    File /nonfatal "..\..\README.md"
    WriteUninstaller "$INSTDIR\uninstall.exe"
    CreateDirectory "$SMPROGRAMS\kokomc"
    CreateShortcut "$SMPROGRAMS\kokomc\kokomc.lnk" "$INSTDIR\kokomc.exe"
    CreateShortcut "$DESKTOP\kokomc.lnk" "$INSTDIR\kokomc.exe"
    WriteRegStr HKCU "Software\kokomc" "InstallDir" "$INSTDIR"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\kokomc" "DisplayName" "kokomc"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\kokomc" "UninstallString" '"$INSTDIR\uninstall.exe"'
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\kokomc" "DisplayIcon" '"$INSTDIR\kokomc.exe"'
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\kokomc" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\kokomc" "Publisher" "kokomc"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\kokomc" "URLInfoAbout" "https://github.com/74mdi/kokomc"
SectionEnd

Section "Uninstall"
    Delete "$INSTDIR\kokomc.exe"
    Delete "$INSTDIR\README.md"
    Delete "$INSTDIR\uninstall.exe"
    RMDir "$INSTDIR"
    Delete "$SMPROGRAMS\kokomc\kokomc.lnk"
    RMDir "$SMPROGRAMS\kokomc"
    Delete "$DESKTOP\kokomc.lnk"
    DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\kokomc"
    DeleteRegKey HKCU "Software\kokomc"
SectionEnd
