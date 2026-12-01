# Lab 12-01 — semver parse
#
# WHY: Semver parsing drives dependency gates and release automation.
# WORKED EXAMPLE: parse / cmp_semver 1.2.0 < 1.10.0
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::Semver;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(parse_semver cmp_semver);

sub parse_semver {
    my ($s) = @_;
    return unless $s =~ /\A(\d+)\.(\d+)\.(\d+)\z/;
    return { major => 0+$1, minor => 0+$2, patch => 0+$3 };
}

sub cmp_semver {
    my ($a, $b) = @_;
    my $pa = parse_semver($a) or die "bad $a";
    my $pb = parse_semver($b) or die "bad $b";
    for my $k (qw(major minor patch)) {
        return $pa->{$k} <=> $pb->{$k} if $pa->{$k} != $pb->{$k};
    }
    return 0;
}

1;
