# Lab 02-01 — bless ctor
#
# WHY: bless is the OOP primitive; constructors must validate and return proper class.
# WORKED EXAMPLE: Counter->new(0)->inc->value == 1
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::Counter;
use strict;
use warnings;

sub new {
    my ($class, $start) = @_;
    $start //= 0;
    die "start must be number" if $start !~ /^-?\d+$/;
    return bless { value => 0+$start }, $class;
}

sub value { $_[0]->{value} }

sub inc {
    my ($self, $n) = @_;
    $n //= 1;
    $self->{value} += $n;
    return $self; # fluent
}

1;
