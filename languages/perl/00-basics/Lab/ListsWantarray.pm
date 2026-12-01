# Lab 00-02 — lists wantarray
#
# WHY: wantarray lets one API return list or count; misuse flattens refs and corrupts data.
# WORKED EXAMPLE: items() in list=(a,b); in scalar=2; take_slice([1..5],1,3)=(2,3,4)
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::ListsWantarray;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(items take_slice pairwise_sum);

my @ITEMS = qw(a b c);

sub items {
    return wantarray ? @ITEMS : scalar @ITEMS;
}

# Non-destructive slice of arrayref
sub take_slice {
    my ($aref, $start, $end) = @_;
    return @{$aref}[$start .. $end];
}

sub pairwise_sum {
    my ($a, $b) = @_;
    my @out;
    for my $i (0 .. $#$a) {
        push @out, ($a->[$i] // 0) + ($b->[$i] // 0);
    }
    return @out;
}

1;
