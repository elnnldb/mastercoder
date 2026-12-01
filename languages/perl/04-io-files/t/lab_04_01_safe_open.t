use strict;
use warnings;
use Test::More;
use FindBin;
use File::Temp qw(tempdir);
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::SafeOpen qw(read_file write_file);

my $dir = tempdir(CLEANUP => 1);
my $path = "$dir/x.txt";
write_file($path, "café\n");
is(read_file($path), "café\n");
ok(!eval { read_file("$dir/missing"); 1 });

done_testing;
