export const compatibility = [
  {
    system: 'macOS',
    versions: '13.3 or later',
    idle: 'Tested on macOS 26, Apple silicon',
    lid: 'Implemented, not yet confirmed on hardware',
  },
  {
    system: 'Windows',
    versions: '10 and 11',
    idle: 'Automated tests pass, app not yet tried on a real computer',
    lid: 'Implemented, not yet confirmed on hardware',
  },
  {
    system: 'Linux',
    versions: 'with systemd-logind, such as Ubuntu, Debian, Fedora and Arch',
    idle: 'Tested against systemd-logind on Debian 12; GNOME and KDE not yet tested',
    lid: 'Implemented, not yet confirmed on hardware',
  },
]
