use strict;
use warnings;
use Test::More;
use FindBin;
use File::Temp qw(tempdir);
use lib "$FindBin::Bin/..", "$FindBin::Bin/../../lib";
use Lab::AtomicFlock qw(atomic_write with_lock);

my $dir = tempdir(CLEANUP => 1);
my $path = "$dir/cfg";
atomic_write($path, "v=1\n");
open my $fh, '<', $path or die $!;
is(scalar <$fh>, "v=1\n");
close $fh;
my $n = with_lock("$dir/lck", sub { 41 + 1 });
is($n, 42);

done_testing;
