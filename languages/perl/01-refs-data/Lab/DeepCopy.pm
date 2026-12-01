# Lab 01-02 — deep copy
#
# WHY: Shallow copy shares nested refs; mutations leak across caches and jobs.
# WORKED EXAMPLE: deep_copy hash/array; mutate original leaves copy intact
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::DeepCopy;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(deep_copy);

sub deep_copy {
    my ($node) = @_;
    return $node if !ref $node;
    if (ref $node eq 'HASH') {
        my %h;
        for my $k (keys %$node) {
            $h{$k} = deep_copy($node->{$k});
        }
        return \%h;
    }
    if (ref $node eq 'ARRAY') {
        return [ map { deep_copy($_) } @$node ];
    }
    # scalars refs / blessed: return as-is for this lab
    return $node;
}

1;
