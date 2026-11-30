# Lab 07-02 — safe ipc
#
# WHY: Shell-out with interpolated strings is an injection hole; use list-form pipe/open.
# WORKED EXAMPLE: capture_cmd runs argv list; returns stdout+exit
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::SafeIPC;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(capture_cmd);

sub capture_cmd {
    my (@argv) = @_;
    die "argv required" unless @argv;
    # list-form open — no shell
    open my $fh, '-|', @argv or die "open: $!";
    local $/;
    my $out = <$fh>;
    close $fh;
    my $code = $? >> 8;
    return { stdout => $out // '', exit => $code };
}

1;
