# Lab 12-02 — meta requires
#
# WHY: META requires/runtime sketch validates dependency declarations before ship.
# WORKED EXAMPLE: check_requires(%have) fails on missing; passes when satisfied
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::MetaRequires;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(check_requires);

sub check_requires {
    my ($requires, $have) = @_;
    my @missing;
    for my $mod (sort keys %$requires) {
        my $need = $requires->{$mod};
        my $got = $have->{$mod};
        if (!defined $got) {
            push @missing, $mod;
            next;
        }
        # naive numeric version compare for lab
        if ($got < $need) {
            push @missing, "$mod>=$need (have $got)";
        }
    }
    return { ok => !@missing, missing => \@missing };
}

1;
