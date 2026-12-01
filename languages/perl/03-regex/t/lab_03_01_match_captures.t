use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::MatchCaptures qw(parse_email parse_semver);

is_deeply(parse_email('a@b.co'), { user => 'a', domain => 'b.co' });
ok(!parse_email('not-an-email'));
is_deeply(parse_semver('1.2.3'), { major => 1, minor => 2, patch => 3 });

done_testing;
