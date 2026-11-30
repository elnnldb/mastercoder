use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::ScalarsContext qw(defined_or len_or_zero first_or);

is(defined_or(undef, 'x'), 'x', 'defined-or undef');
is(defined_or('', 'x'), '', 'defined-or keeps empty');
is(len_or_zero(undef), 0, 'len undef');
is(len_or_zero('hey'), 3, 'len hey');
is(first_or(undef, undef, 1, 2), 1, 'first defined');
ok(!defined first_or(undef, undef), 'all undef');

done_testing;
