use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::ListsWantarray qw(items take_slice pairwise_sum);

my @list = items();
is_deeply(\@list, [qw(a b c)], 'list context');
is(scalar items(), 3, 'scalar context count');
is_deeply([take_slice([1,2,3,4,5], 1, 3)], [2,3,4], 'slice');
is_deeply([pairwise_sum([1,2], [10,20])], [11,22], 'pairwise');

done_testing;
