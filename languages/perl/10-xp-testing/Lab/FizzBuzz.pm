# Lab 10-01 — tdd fizzbuzz
#
# WHY: TDD: red → green → refactor; FizzBuzz is the discipline drill.
# WORKED EXAMPLE: fizzbuzz(15)='FizzBuzz'
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::FizzBuzz;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(fizzbuzz);

sub fizzbuzz {
    my ($n) = @_;
    die "n" unless defined $n && $n =~ /^\d+$/;
    return 'FizzBuzz' if $n % 15 == 0;
    return 'Fizz' if $n % 3 == 0;
    return 'Buzz' if $n % 5 == 0;
    return "$n";
}

1;
