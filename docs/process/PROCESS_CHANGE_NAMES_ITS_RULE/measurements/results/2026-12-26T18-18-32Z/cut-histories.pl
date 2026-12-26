# today's cards and histories cut to what stood before a case: perl cut.pl <src docs/process> <dst docs/process> <cutoff day> <max feature> <same-day tasks kept, comma list> <task limits F:T,...>
use strict; use File::Path qw(make_path remove_tree); use File::Find;
my($src,$dst,$cut,$maxf,$same,$lim)=@ARGV; my %same=map{$_=>1}split/,/,($same//''); my %lim=map{split/:/}split/,/,($lim//'');
sub later{ my($s)=@_;
  while($s=~/\b(20\d\d-\d\d-\d\d)/g){return 1 if $1 gt $cut}
  while($s=~/\b(\d{3}) (?:repair )?T(\d+)/g){return 1 if $1>$maxf or (exists $lim{$1} and $2>$lim{$1})}
  return 1 if $s=~/\bS\d{2,4}\b/ or $s=~/\bfeature (\d{3})\b/ && $1>$maxf;
  while($s=~/\bRN-(\d+)/g){return 1 if $1>=($ENV{RN}//999)} 0 }
my %n; opendir(my $d,$src); my @id=sort grep{/^[A-Z_]+$/ && -d "$src/$_"}readdir $d;
remove_tree(map{"$dst/$_"}grep{-d "$dst/$_"} do{ if(opendir(my $e,$dst)){grep{/^[A-Z_]+$/}readdir $e}else{()} });
for my $i(@id){ my(%kept,%gone,@files);
  find(sub{push @files,$File::Find::name if /\.md$/ && $File::Find::name=~m{/history(\.md|/[^/]+\.md)$}},"$src/$i"); my %out;
  for my $f(sort @files){ open my $h,'<',$f; local $/; my $t=<$h>; my @e=split /^(?=## )/m,$t; my $o='';
    for my $e(@e){ next unless $e=~/^## (.*)/; my $hd=$1; my @d=sort($hd=~/(20\d\d-\d\d-\d\d)/g); @d=sort($e=~/(20\d\d-\d\d-\d\d)/g) unless @d;
      my @tk=$hd=~/\b(\d{3} T\d+)/g;
      my $keep=@d && $d[0] le $cut; $keep=0 if $keep && $d[0] eq $cut && !grep{$same{$_}}@tk;
      unless($keep){$n{gone}++; $gone{$_}++ for $e=~/`([a-z0-9_]+)`/g; next}
      $n{kept}++; my($h1,@b)=split /\n(?=- |  - )/,$e;
      $h1=~s{ (?:to|and) (20\d\d-\d\d-\d\d)}{$1 gt $cut ? "" : $&}ge; if(later($h1)){ $h1=~s/[;,][^;,()]*(?=[;,)])//g while later($h1) && $h1=~/[;,][^;,()]*[;,)]/ && ($n{hd}++<9999) && $h1=~s/[;,]([^;,()]*)(?=\)[^)]*$)//; print "HEAD $i: $h1\n" if later($h1)}
      my @k=grep{ !later($_) or do{$n{bul}++; $gone{$_}++ for $_=~/`([a-z0-9_]+)`/g; 0} }@b;
      my $x=join("\n",$h1,@k); $x=~s/\s*$/\n\n/; $kept{$_}++ for $x=~/`([a-z0-9_]+)`/g; $o.=$x }
    (my $r=$f)=~s{^\Q$src\E/}{}; $out{$r}=$o if $o ne '' }
  next unless %out; $n{ident}++;
  for(keys %out){ my $p="$dst/$_"; (my $q=$p)=~s{/[^/]+$}{}; make_path($q); open my $w,'>',$p; print $w $out{$_} }
  if(open my $h,'<',"$src/$i/CLAUDE.md"){ local $/; my $c=<$h>; $c=~s/<!--.*?-->\n?//gs; my @p=split /\n(?=- |\n)/,$c; my $first=shift @p;
    my @k=grep{ my $p=$_; if($p=~/^\n*- `([a-z0-9_]+)`/){ my $r=$1; my $x=(!$kept{$r}&&$gone{$r})||later($p); $n{rule}++ if $x; !$x } else { $p=~/^\n*- / ? !later($p) : 0 } }@p;
    open my $w,'>',"$dst/$i/CLAUDE.md"; print $w join("\n",$first,'',map{s/^\n+//r}@k),"\n" } }
print join(' ',map{"$_=$n{$_}"}sort keys %n),"\n";
