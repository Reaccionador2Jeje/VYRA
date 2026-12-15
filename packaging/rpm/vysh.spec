Name:           vysh
Version:        %{version}
Release:        %{release}
Summary:        VYSH independent command shell
License:        MIT
BuildArch:      %{_target_cpu}

%description
VYSH is an independent command shell with a terminal-first visual language.

%prep

%build

%install
mkdir -p %{buildroot}/usr/bin
install -m 0755 %{_sourcedir}/vysh %{buildroot}/usr/bin/vysh

%files
/usr/bin/vysh

%changelog
* Tue Dec 15 2026 AtDev
- Initial automated package build
