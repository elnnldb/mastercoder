use strict;
use warnings;
use Test::More;
use FindBin;
use File::Temp qw(tempdir);
use File::Spec;
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::PathJail qw(resolve_in_root);

my $root = tempdir(CLEANUP => 1);
my $p = resolve_in_root($root, 'a/b.txt');
like($p, qr/a/);
ok(!eval { resolve_in_root($root, '../x'); 1 });
ok(!eval { resolve_in_root($root, '/etc/passwd'); 1 });

done_testing;
