# Lab 14-01 — api surface
#
# WHY: Public API is what you export; everything else is private and may vanish.
# WORKED EXAMPLE: Stats API: add/mean; internals not exported
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::Stats;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(new_stats);
our $VERSION = '1.0.0';

sub new_stats {
    return bless { n => 0, sum => 0 }, 'Lab::Stats';
}

sub add {
    my ($self, $x) = @_;
    $self->{n}++;
    $self->{sum} += $x;
    return $self;
}

sub mean {
    my ($self) = @_;
    return undef if $self->{n} == 0;
    return $self->{sum} / $self->{n};
}

sub _raw { $_[0]->{sum} }  # private

1;
