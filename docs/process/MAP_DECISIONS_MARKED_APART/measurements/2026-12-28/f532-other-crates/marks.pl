# Per module of the gate and guard crates: its ties, and the decisions it cites, those marked as the maps' apart. A module is a file with the folder of its name.
# usage: marks.pl <uniq -c of the files in the TIES= lists> <the marked decisions, one a line>
use strict; my($pf,$md)=@ARGV; my(%m,%t,%f,%c,%all);
open F,$md; while(<F>){chomp;s/\s//g;$m{$_}=1}
opendir D,"docs/process"; $all{$_}=1 for grep{/^[A-Z][A-Z_]+$/}readdir D;
open F,$pf; while(<F>){/(\d+) (\S+)/ and $t{$2}=$1}
my %files=map{$_=>1}split /\n/,`git ls-files 'rust/gate/*.rs' 'rust/guard/*.rs'`;
$files{$_}=1 for grep{m{^rust/(gate|guard)/.*\.rs$}}keys %t;
my %mod;
for my $f(keys %files){ my $p=$f; $p=~s/\.rs$//;
  # climb to the highest ancestor whose own .rs stands, but not a crate's lib/top or a bare grouping file
  my @p=split m{/},$p; my $i; my $src; for(0..$#p){$src=$_ if $p[$_] eq 'src'}
  my $best=$p; if(defined $src){ for my $j($src+1..$#p){my $q=join'/',@p[0..$j]; my $q2="$q.rs";
     if($files{$q2}){ my $s=-s $q2; next if $j<$#p && $j<=$src+1; $best=$q; last } } }
  $mod{$best}{$f}=1; }
for my $b(keys %mod){ my($n,$mm,$ff,%w,%x)=(0,0,0); for my $f(keys %{$mod{$b}}){ $n+=$t{$f}||0; open G,$f or next; local $/; my $s=<G>;
   next if 0; while($s=~/\b([A-Z][A-Z]+(?:_[A-Z]+)+)\.[a-z_]+/g){ next unless $all{$1}; if($m{$1}){$mm++;$w{$1}=1}else{$ff++;$x{$1}=1} } }
  printf "%5d %3d files  maps %d(%s)  factory %d(%s)  %s\n",$n,scalar(keys %{$mod{$b}}),$mm,join(',',sort keys %w),$ff,scalar(keys %x),$b if $n||$mm; }
