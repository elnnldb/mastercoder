# Lab 11-02 — partial settle
#
# WHY: Batch jobs must settle successes and report failures without losing progress.
# WORKED EXAMPLE: settle([ok,fail,ok]) -> {ok=>[...], err=>[...]}
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::PartialSettle;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(settle);

sub settle {
    my ($items, $code) = @_;
    my (@ok, @err);
    for my $i (0 .. $#$items) {
        local $@;
        my $r = eval { $code->($items->[$i], $i) };
        if ($@) {
            chomp(my $e = $@);
            push @err, { index => $i, item => $items->[$i], error => $e };
        } else {
            push @ok, { index => $i, result => $r };
        }
    }
    return { ok => \@ok, err => \@err };
}

1;
