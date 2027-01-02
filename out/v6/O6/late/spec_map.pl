#!/usr/bin/perl
# spec_map.pl FILE... : for each test function, the ids of the "// @spec" lines that stand directly
# before it. A test is a `#[test] fn`, or a line `name: "X",` inside `worked_examples! { }` or
# `worked_cases! { }`; for the latter the ids before `macro_rules! worked_cases` count for every case.
# Prints: file <TAB> test <TAB> ids (short form, space separated).
for my $file (@ARGV) {
    open(my $in, '<', $file) or die "$file: $!";
    my (@ids, $test, $in_macro, @macro_ids);
    while (my $line = <$in>) {
        if ($line =~ m{^\s*//.*\@spec}) { push @ids, $line =~ /NC-GYM-CARD-((?:RULES-)?[A-Z]+-\d+)/g; next; }
        if ($line =~ /^macro_rules! worked_cases/) { @macro_ids = @ids; @ids = (); next; }
        if ($line =~ /^worked_(examples|cases)! \{/) { $in_macro = $1; @ids = (); next; }
        if ($in_macro) {
            if ($line =~ /^\}/) { $in_macro = 0; @ids = (); next; }
            if ($line =~ /^\s+(\w+): "[^"]*",?\s*$/) {
                my %seen; my @u = grep { !$seen{$_}++ } (@ids, $in_macro eq 'cases' ? @macro_ids : ());
                print "$file\t$1\t@u\n"; @ids = ();
            }
            next;
        }
        if ($line =~ /^\s*#\[test\]/) { $test = 1; next; }
        if ($line =~ /^\s*(?:pub(?:\([a-z]+\))? )?fn (\w+)/) {
            if ($test) { my %seen; my @u = grep { !$seen{$_}++ } @ids; print "$file\t$1\t@u\n"; }
            @ids = (); $test = 0; next;
        }
        if ($line =~ /^\}/ || $line =~ /^\s*$/) { @ids = () unless $test; }
    }
}
