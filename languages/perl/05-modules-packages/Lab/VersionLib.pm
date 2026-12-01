# Lab 05-02 — version lib
#
# WHY: Version assertions catch ABI drift; use lib / FindBin keeps labs and apps portable.
# WORKED EXAMPLE: require_version; with_lib_path prepends and restores @INC
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::VersionLib;
use strict;
use warnings;
use Exporter 'import';
our $VERSION = '1.2.0';
our @EXPORT_OK = qw(require_version with_lib_path our_version);

sub our_version { $VERSION }

sub require_version {
    my ($need) = @_;
    my @have = split /\./, $VERSION;
    my @want = split /\./, $need;
    for my $i (0 .. $#want) {
        my $h = $have[$i] // 0;
        my $w = $want[$i] // 0;
        return 1 if $h > $w;
        die "need $need, have $VERSION" if $h < $w;
    }
    return 1;
}

sub with_lib_path {
    my ($path, $code) = @_;
    local @INC = ($path, @INC);
    return $code->();
}

1;
