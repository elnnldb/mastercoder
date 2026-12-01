# Lab 04-02 — atomic flock
#
# WHY: Partial writes corrupt configs; write temp + rename, and flock for exclusivity.
# WORKED EXAMPLE: atomic_write; with_lock serializes critical section
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::AtomicFlock;
use strict;
use warnings;
use Fcntl qw(:flock);
use File::Basename qw(dirname);
use Exporter 'import';
our @EXPORT_OK = qw(atomic_write with_lock);

sub atomic_write {
    my ($path, $content) = @_;
    my $tmp = "$path.tmp.$$";
    open my $fh, '>:raw', $tmp or die "tmp: $!";
    print {$fh} $content;
    close $fh or die "close tmp: $!";
    rename $tmp, $path or die "rename: $!";
    return 1;
}

sub with_lock {
    my ($lock_path, $code) = @_;
    open my $lk, '>>', $lock_path or die "lock open: $!";
    flock($lk, LOCK_EX) or die "flock: $!";
    my $result = eval { $code->() };
    my $err = $@;
    flock($lk, LOCK_UN);
    close $lk;
    die $err if $err;
    return $result;
}

1;
