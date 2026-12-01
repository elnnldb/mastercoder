# Lab 03-01 — match captures
#
# WHY: Unnamed captures are brittle; named captures document intent and survive reorder.
# WORKED EXAMPLE: parse_email extracts user/domain; parse_semver major.minor.patch
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::MatchCaptures;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(parse_email parse_semver);

sub parse_email {
    my ($s) = @_;
    return unless defined $s;
    if ($s =~ /\A (?<user>[\w.+-]+) @ (?<domain>[\w.-]+\.[A-Za-z]{2,}) \z/x) {
        return { user => $+{user}, domain => $+{domain} };
    }
    return;
}

sub parse_semver {
    my ($s) = @_;
    return unless defined $s;
    if ($s =~ /\A (?<major>\d+) \. (?<minor>\d+) \. (?<patch>\d+) \z/x) {
        return { major => 0+$+{major}, minor => 0+$+{minor}, patch => 0+$+{patch} };
    }
    return;
}

1;
