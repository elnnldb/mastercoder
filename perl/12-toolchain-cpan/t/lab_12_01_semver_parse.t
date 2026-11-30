use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::Semver qw(parse_semver cmp_semver);

is_deeply(parse_semver('1.2.3'), { major => 1, minor => 2, patch => 3 });
ok(cmp_semver('1.2.0', '1.10.0') < 0);
is(cmp_semver('2.0.0', '2.0.0'), 0);

done_testing;
