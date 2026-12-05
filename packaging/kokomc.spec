# prebuilt binary: no debuginfo subpackage
%global debug_package %{nil}

Name:           kokomc
Version:        %{ver}
Release:        1%{?dist}
Summary:        A small fast Minecraft launcher
License:        MIT
URL:            https://github.com/74mdi/kokomc
Source0:        kokomc-%{ver}.tar.gz
Requires:       fontconfig libxkbcommon

%description
A small fast Minecraft launcher with a Slint window and a full command line.
Offline accounts first, Microsoft sign-in optional, mods and modpacks from
Modrinth, every GUI feature also a command.

%prep
%setup -q

%build
# prebuilt upstream binary, nothing to compile here

%install
mkdir -p %{buildroot}/usr/bin %{buildroot}/usr/share/applications %{buildroot}/usr/share/icons/hicolor/256x256/apps
install -m755 kokomc %{buildroot}/usr/bin/kokomc
install -m644 kokomc.desktop %{buildroot}/usr/share/applications/kokomc.desktop
install -m644 icon-256.png %{buildroot}/usr/share/icons/hicolor/256x256/apps/kokomc.png

%files
/usr/bin/kokomc
/usr/share/applications/kokomc.desktop
/usr/share/icons/hicolor/256x256/apps/kokomc.png

%changelog
* Sat Dec 05 2026 7amdi <https://7amdi.is-a.dev> - 0.0.1-1
- first public pre-release
