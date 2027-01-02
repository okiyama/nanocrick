#!/usr/bin/perl
# spec_map.pl FILE... : for each #[test] function, the ids of the "// @spec" lines that stand directly
# before it. Prints: file <TAB> test <TAB> ids (short form, space separated).
for my $file (@ARGV) {
    open(my $in, '<', $file) or die "$file: $!";
    my (@ids, $test);
    while (my $line = <$in>) {
        if ($line =~ m{^\s*//.*\@spec}) { push @ids, $line =~ /NC-GYM-CARD-((?:RULES-)?[A-Z]+-\d+)/g; next; }
        if ($line =~ /^\s*#\[test\]/) { $test = 1; next; }
        if ($line =~ /^\s*(?:pub(?:\([a-z]+\))? )?fn (\w+)/) {
            if ($test) { my %seen; my @u = grep { !$seen{$_}++ } @ids; print "$file\t$1\t@u\n"; }
            @ids = (); $test = 0; next;
        }
        if ($line =~ /^\}/ || $line =~ /^\s*$/) { @ids = () unless $test; }
    }
}
