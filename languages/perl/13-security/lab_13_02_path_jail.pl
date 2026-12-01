# Lab 13-02 — path jail
#
# WHY: Path jail resolves and rejects escapes outside the root — critical for file APIs.
# WORKED EXAMPLE: resolve_in_root('/jail', 'a/b') ok; '../x' dies
# HARD MODE: Wipe subs; rebuild blind.
#
package Lab::PathJail;
use strict;
use warnings;
use File::Spec;
use Cwd qw(abs_path);
use Exporter 'import';
our @EXPORT_OK = qw(resolve_in_root);

sub resolve_in_root {
    my ($root, $user_path) = @_;
    die "root" unless defined $root && -d $root;
    die "path" unless defined $user_path;
    die "absolute user path" if File::Spec->file_name_is_absolute($user_path);
    die "traversal" if $user_path =~ /(^|\/)\.\.(\/|$)/;
    my $joined = File::Spec->catfile($root, $user_path);
    # For lab: normalize without requiring file existence
    my @parts;
    for my $p (File::Spec->splitdir($joined)) {
        next if $p eq '' || $p eq '.';
        if ($p eq '..') {
            pop @parts if @parts;
            next;
        }
        push @parts, $p;
    }
    my $norm = File::Spec->catdir(@parts);
    my $root_norm = do {
        my @r;
        for my $p (File::Spec->splitdir($root)) {
            next if $p eq '' || $p eq '.';
            push @r, $p if $p ne '..';
        }
        File::Spec->catdir(@r);
    };
    # Ensure norm starts with root_norm
    if ($norm ne $root_norm && index($norm, $root_norm . '/') != 0 && index($norm, $root_norm) != 0) {
        # On some platforms catdir may differ; compare prefix of parts
        my @np = File::Spec->splitdir($norm);
        my @rp = File::Spec->splitdir($root_norm);
        for my $i (0 .. $#rp) {
            die "escape" unless defined $np[$i] && $np[$i] eq $rp[$i];
        }
    }
    return File::Spec->catfile($root, split m{/}, $user_path);
}

1;
