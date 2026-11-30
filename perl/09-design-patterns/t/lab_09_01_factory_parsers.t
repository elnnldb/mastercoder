use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::FactoryParsers qw(parse);

is_deeply(parse('kv', 'a=1 b=2'), { a => 1, b => 2 });
is_deeply(parse('json', '{"a":1,"b":"x"}'), { a => 1, b => 'x' });

done_testing;
