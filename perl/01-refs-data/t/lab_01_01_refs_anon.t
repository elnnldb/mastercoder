use strict;
use warnings;
use Test::More;
use FindBin;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::RefsAnon qw(make_person nest_push get_path);

my $p = make_person('Ada', 36);
is($p->{name}, 'Ada');
nest_push($p, 'math');
is_deeply($p->{tags}, ['math']);
my $tree = { a => [ { b => 42 } ] };
is(get_path($tree, 'a', 0, 'b'), 42);

done_testing;
