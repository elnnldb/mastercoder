use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::DeepCopy qw(deep_copy);

my $orig = { a => [1, { x => 2 }] };
my $copy = deep_copy($orig);
$orig->{a}[1]{x} = 99;
is($copy->{a}[1]{x}, 2, 'deep independent');
is($orig->{a}[1]{x}, 99, 'orig mutated');

done_testing;
