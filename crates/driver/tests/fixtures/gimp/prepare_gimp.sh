#!/bin/sh
# Unpacks GIMP 3.2.2 from Ubuntu 26.04's archive into the folder $1, for record.py to run, or with
# 2.8 as $2 GIMP 2.8.22 from that of Ubuntu 18.04, for ../gimp_xcf/record_older.py. Run it as
# root, on any Debian or Ubuntu machine with amd64 processors. It takes about 1 GB and a minute, and
# changes nothing outside $1 but two mounts in it, which `umount $1/root/proc $1/root/dev` undoes.
#
# The packages are only unpacked, never installed, so none of their own scripts run. Nobody who
# works on the image library may read the plug-ins and scripts among them: GIMP is GPL (see
# README.md).
set -eu
base=$1
release=resolute
programs="gimp=3.2.2-1 gir1.2-gimp-3.0=3.2.2-1 python3-gi"
if [ "${2:-}" = 2.8 ]; then
    release=bionic
    programs="gimp=2.8.22-1 python2.7"
fi
mkdir -p "$base/etc/apt/preferences.d" "$base/etc/apt/apt.conf.d" "$base/var/lib/dpkg" \
    "$base/var/lib/apt/lists/partial" "$base/var/cache/apt/archives/partial" "$base/root"
key=/usr/share/keyrings/ubuntu-archive-keyring.gpg
echo "deb [signed-by=$key] http://archive.ubuntu.com/ubuntu $release main universe" \
    > "$base/etc/apt/sources.list"
: > "$base/var/lib/dpkg/status"
apt="apt-get -o Dir=$base -o Dir::State::status=$base/var/lib/dpkg/status -o APT::Architecture=amd64
    -o APT::Install-Recommends=false -o APT::Sandbox::User=root"
$apt update
$apt install -y --download-only $programs bash coreutils libglib2.0-bin fonts-dejavu-core
for package in "$base"/var/cache/apt/archives/*.deb; do
    dpkg-deb --fsys-tarfile "$package" | tar -x -P --keep-directory-symlink -C "$base/root"
done
for folder in bin usr/bin; do
    [ ! -e "$base/root/$folder/bash" ] || ln -sf bash "$base/root/$folder/sh"
done
chroot "$base/root" /usr/bin/glib-compile-schemas /usr/share/glib-2.0/schemas
mkdir -p "$base/root/work"
mount -t proc proc "$base/root/proc"
mount --bind /dev "$base/root/dev"
