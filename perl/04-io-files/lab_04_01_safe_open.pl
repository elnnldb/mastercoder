# Lab 04-01 — safe open
#
# WHY: Two-arg open invites injection; always use 3-arg open and check success.
# WORKED EXAMPLE: read_file / write_file with encoding layer :encoding(UTF-8)
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::SafeOpen;
use strict;
use warnings;
use Exporter 'import';
our @EXPORT_OK = qw(read_file write_file);

sub write_file {
    my ($path, $content) = @_;
    open my $fh, '>:encoding(UTF-8)', $path
        or die "write_file $path: $!";
    print {$fh} $content;
    close $fh or die "close $path: $!";
    return 1;
}

sub read_file {
    my ($path) = @_;
    open my $fh, '<:encoding(UTF-8)', $path
        or die "read_file $path: $!";
    local $/;
    my $data = <$fh>;
    close $fh;
    return $data;
}

1;
