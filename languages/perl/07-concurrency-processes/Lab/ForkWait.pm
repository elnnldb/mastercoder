# Lab 07-01 — fork wait
#
# WHY: fork without wait creates zombies; exit codes must be decoded from wait status.
# WORKED EXAMPLE: run_child returns exit code; map children
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::ForkWait;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(run_child exit_code);

sub exit_code {
    my ($status) = @_;
    return $status >> 8;
}

sub run_child {
    my ($code) = @_;
    my $pid = fork();
    die "fork: $!" unless defined $pid;
    if ($pid == 0) {
        my $rc = $code->();
        exit($rc // 0);
    }
    waitpid($pid, 0);
    return exit_code($?);
}

1;
