Name: ageofnations
Version: %{version}
Release: 1
Summary: Real-time strategy through the ages
License: MIT
URL: https://github.com/arturodz/ageofnations
# Opened while running, so rpm does not find them itself.
Requires: libGL.so.1()(64bit) libX11.so.6()(64bit) libXi.so.6()(64bit) libxkbcommon.so.0()(64bit)
%global debug_package %{nil}
%global __os_install_post %{nil}

%description
Build a town, raise armies and fight computer or online opponents
as one of many civilizations.

%install
cp -a %{root}/. %{buildroot}/

%files
/usr/bin/ageofnations
/usr/bin/ageofnations-server
/usr/lib/ageofnations
/usr/share/applications/ageofnations.desktop
/usr/share/icons/hicolor/512x512/apps/ageofnations.png
/usr/share/doc/ageofnations
