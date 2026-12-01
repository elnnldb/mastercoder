# Lab 14-02 — deprecation compat
#
# WHY: Deprecations need a window: warn once, keep old alias, document removal version.
# WORKED EXAMPLE: legacy_name warns and delegates; preferred API silent
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::Deprecation;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(compute legacy_compute);
our $VERSION = '2.0.0';
our $WARNED = 0;

sub compute {
    my ($x) = @_;
    return $x * $x;
}

sub legacy_compute {
    my ($x) = @_;
    unless ($WARNED) {
        warn "legacy_compute is deprecated; use compute. Will remove in 3.0\n";
        $WARNED = 1;
    }
    return compute($x);
}

1;
