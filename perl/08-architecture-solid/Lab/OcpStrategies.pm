# Lab 08-02 — ocp strategies
#
# WHY: Open for extension via strategy map; closed for modification of core pricing.
# WORKED EXAMPLE: price_with(discount strategy); register new without editing core
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::OcpStrategies;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(register_discount price_with);

my %STRATEGIES = (
    none   => sub { $_[0] },
    percent => sub { my ($p, $pct) = @_; $p * (1 - $pct/100) },
);

sub register_discount {
    my ($name, $code) = @_;
    $STRATEGIES{$name} = $code;
}

sub price_with {
    my ($price, $name, @args) = @_;
    my $fn = $STRATEGIES{$name} or die "unknown discount $name";
    return 0 + sprintf('%.2f', $fn->($price, @args));
}

1;
