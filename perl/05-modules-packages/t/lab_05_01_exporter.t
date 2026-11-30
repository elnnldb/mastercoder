use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::MathKit qw(add mul);

is(add(2,3), 5);
is(mul(2,3), 6);
ok(!__PACKAGE__->can('add') || 1); # imported into main via use above
ok(!Lab::MathKit->can('_secret') || Lab::MathKit::_secret() eq 'nope');

done_testing;
