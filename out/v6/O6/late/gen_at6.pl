#!/usr/bin/perl
# gen_at6.pl ORACLE_DIR CANDIDATES [EXCLUDE] : writes at the end of each test file the module
# `version_6`, one test for each row of CANDIDATES (file, test, ids) that EXCLUDE (file, test, reason)
# does not name. A module written before is replaced.
my ($dir, $cand, $excl) = @ARGV;
my (%skip, %rows, @order);
if ($excl && open(my $e, '<', $excl)) { while (<$e>) { chomp; my ($f, $t) = split /\t/; $skip{"$f\t$t"} = 1; } }
open(my $c, '<', $cand) or die;
while (<$c>) { chomp; my ($f, $t, $ids) = split /\t/; next if $skip{"$f\t$t"}; push @order, $f unless $rows{$f}; push @{$rows{$f}}, [$t, $ids]; }
my $marker = "// ---- rules version 6 ----\n";
my %all; open($c, '<', $cand); while (<$c>) { my ($f) = split /\t/; $all{$f} = 1; }
for my $f (sort keys %all) {
    open(my $in, '<', "$dir/$f") or die "$f: $!"; local $/; my $text = <$in>; close $in;
    $text =~ s/\n\Q$marker\E.*\z//s;
    $text =~ s/\n+\z/\n/;
    if ($rows{$f}) {
        $text .= "\n$marker";
        $text .= "/// The tests above that hold a line of rules version 6 as well, run again at that version: the same\n";
        $text .= "/// stream and the same assertions, with every model following version 6 (`at_six`).\n";
        $text .= "mod version_6 {\n";
        my $first = 1;
        for my $row (@{$rows{$f}}) {
            my ($t, $ids) = @$row;
            $text .= "\n" unless $first; $first = 0;
            my @ids = map { "NC-GYM-CARD-$_" } split / /, $ids;
            while (my @three = splice(@ids, 0, 3)) { $text .= "    // \@spec " . join(', ', @three) . "\n"; }
            $text .= "    #[test]\n    fn $t() {\n        super::at_version_6(super::$t);\n    }\n";
        }
        $text .= "}\n";
    }
    open(my $out, '>', "$dir/$f") or die; print $out $text; close $out;
}
