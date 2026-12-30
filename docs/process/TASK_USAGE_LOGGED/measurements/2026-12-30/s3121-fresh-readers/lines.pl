use strict; use utf8; binmode STDOUT,':utf8'; local $/; open my $f,'<:utf8',$ARGV[0]; my $t=<$f>;
$t =~ s/^.*?<body>//s; $t =~ s{<span class="all">.*?</span>}{}gs; $t =~ s{</(td|th)>}{ | }g; my (%s,$n);
for (split /\n/, $t){ s/<[^>]*>//g; s/&lt;/</g; s/&gt;/>/g; s/&quot;/"/g; s/&amp;/&/g; s/\s+/ /g; s/^ | $//g; next unless /\w/; my $k=$_; $k=~s/[0-9][0-9.]*//g; $k=~s/\b(min|h|s|under)\b//g; $k=~s/\s+/ /g; next if $s{$k}++; print ++$n,". $_\n"; }
