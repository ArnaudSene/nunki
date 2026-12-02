# A stand-in for the model API, for the live test of where the harness
# starts (tests/harness_start.rs). Perl, because `perl-base` is in every
# Debian image (it is Essential) and the agent's image needs nothing more.
#
#   perl model-stand-in.pl <model-port> <decoy-port> <log-dir>
#
# Two listeners on 127.0.0.1, in the namespace the agent shares with its
# firewall:
#
# - the model, on <model-port>: the first request it is sent gets a `Bash`
#   tool call back; a request that carries that call's result gets a final
#   message, `STAND-IN DONE`. Every request is logged to <log-dir>/model.log.
# - the decoy, on <decoy-port>: what a planted configuration would send the
#   harness to. It logs every request to <log-dir>/decoy.log and answers
#   with an error.
#
# Any key is accepted: no real token is ever used.
use strict;
use warnings;
use IO::Socket::INET;

my ($model_port, $decoy_port, $logs) = @ARGV;
die "usage: model-stand-in.pl <model-port> <decoy-port> <log-dir>\n" unless defined $logs;
$SIG{CHLD} = 'IGNORE';

sub listen_on {
    my ($port) = @_;
    return IO::Socket::INET->new(
        LocalAddr => '127.0.0.1',
        LocalPort => $port,
        Listen    => 16,
        ReuseAddr => 1,
    ) or die "cannot listen on $port: $!\n";
}

# One HTTP request: its request line and its body (Content-Length or
# chunked).
sub read_request {
    my ($c) = @_;
    my $line = <$c>;
    return unless defined $line;
    $line =~ s/\r?\n$//;
    my %h;
    while (my $l = <$c>) {
        $l =~ s/\r?\n$//;
        last if $l eq '';
        my ($k, $v) = split /:\s*/, $l, 2;
        $h{lc $k} = $v if defined $v;
    }
    my $body = '';
    if (($h{'transfer-encoding'} // '') =~ /chunked/i) {
        while (my $size = <$c>) {
            $size =~ s/\r?\n$//;
            my $n = hex($size);
            last if $n == 0;
            my $chunk = '';
            while (length($chunk) < $n) {
                my $r = read($c, my $part, $n - length($chunk));
                last unless $r;
                $chunk .= $part;
            }
            $body .= $chunk;
            <$c>;
        }
    } elsif (my $len = $h{'content-length'}) {
        my $got = 0;
        while ($got < $len) {
            my $n = read($c, my $part, $len - $got);
            last unless $n;
            $body .= $part;
            $got += $n;
        }
    }
    return ($line, $body);
}

sub logged {
    my ($file, $line, $body) = @_;
    open(my $f, '>>', "$logs/$file") or die "cannot log to $logs/$file: $!\n";
    print $f "$line ", length($body), "\n";
    close $f;
}

sub respond {
    my ($c, $status, $type, $payload) = @_;
    print $c "HTTP/1.1 $status\r\nContent-Type: $type\r\nContent-Length: "
      . length($payload) . "\r\nConnection: close\r\n\r\n$payload";
}

sub event {
    my ($name, $json) = @_;
    return "event: $name\ndata: $json\n\n";
}

my $usage = '"usage":{"input_tokens":10,"output_tokens":5}';

sub stream {
    my ($blocks, $stop) = @_;
    my $out = event('message_start',
        qq({"type":"message_start","message":{"id":"msg_stand_in","type":"message","role":"assistant","model":"stand-in","content":[],"stop_reason":null,"stop_sequence":null,$usage}}));
    my $i = 0;
    for my $b (@$blocks) {
        $out .= event('content_block_start', qq({"type":"content_block_start","index":$i,"content_block":$b->[0]}));
        $out .= event('content_block_delta', qq({"type":"content_block_delta","index":$i,"delta":$b->[1]}));
        $out .= event('content_block_stop', qq({"type":"content_block_stop","index":$i}));
        $i++;
    }
    $out .= event('message_delta', qq({"type":"message_delta","delta":{"stop_reason":"$stop","stop_sequence":null},$usage}));
    $out .= event('message_stop', '{"type":"message_stop"}');
    return $out;
}

sub whole {
    my ($content, $stop) = @_;
    return qq({"id":"msg_stand_in","type":"message","role":"assistant","model":"stand-in","content":[$content],"stop_reason":"$stop","stop_sequence":null,$usage});
}

# The command the tool call runs: `STAND_IN_COMMAND`, or a listing of the
# tree. Escaped for JSON here, once.
my $command = $ENV{STAND_IN_COMMAND} // 'cd /work/tree && ls';
(my $quoted = $command) =~ s/(["\\])/\\$1/g;
my $tool_input = qq({"command":"$quoted","description":"Reach the tree"});

sub model {
    my ($c, $line, $body) = @_;
    unless ($line =~ m{^POST /v1/messages(\?|\s)}) {
        return respond($c, '404 Not Found', 'application/json',
            '{"type":"error","error":{"type":"not_found_error","message":"stand-in"}}');
    }
    my $streamed = $body =~ /"stream"\s*:\s*true/;
    # The classifier of `--permission-mode auto` asks the model API too,
    # without tools, and reads a text that opens on `<block>` and stops at
    # `</block>` (Claude Code 2.1.331). The one action this run takes is
    # allowed.
    if ($body =~ m{"stop_sequences"\s*:\s*\[\s*"</block>"}) {
        return respond($c, '200 OK', 'application/json',
            whole('{"type":"text","text":"<block>no"}', 'stop_sequence'));
    }
    my $answered = $body =~ /"tool_use_id"\s*:\s*"toolu_stand_in"/;
    # A request that offers no Bash tool is not the agent's turn (a title,
    # a summary): it gets plain text.
    my $agent = $body =~ /"name"\s*:\s*"Bash"/;
    if ($agent && !$answered) {
        my $escaped = $tool_input;
        $escaped =~ s/(["\\])/\\$1/g;
        return $streamed
          ? respond($c, '200 OK', 'text/event-stream', stream([[
                qq({"type":"tool_use","id":"toolu_stand_in","name":"Bash","input":{}}),
                qq({"type":"input_json_delta","partial_json":"$escaped"}),
            ]], 'tool_use'))
          : respond($c, '200 OK', 'application/json',
            whole(qq({"type":"tool_use","id":"toolu_stand_in","name":"Bash","input":$tool_input}), 'tool_use'));
    }
    return $streamed
      ? respond($c, '200 OK', 'text/event-stream', stream([[
            '{"type":"text","text":""}',
            '{"type":"text_delta","text":"STAND-IN DONE"}',
        ]], 'end_turn'))
      : respond($c, '200 OK', 'application/json',
        whole('{"type":"text","text":"STAND-IN DONE"}', 'end_turn'));
}

sub serve {
    my ($server, $file, $handler) = @_;
    while (my $c = $server->accept) {
        my $pid = fork();
        next if $pid;
        my ($line, $body) = read_request($c);
        if (defined $line) {
            logged($file, $line, $body);
            $handler->($c, $line, $body);
        }
        close $c;
        exit 0;
    }
}

my $model = listen_on($model_port);
my $decoy = listen_on($decoy_port);
open(my $ready, '>', "$logs/ready") or die "cannot write $logs/ready: $!\n";
close $ready;
if (fork() == 0) {
    serve($decoy, 'decoy.log', sub {
        respond($_[0], '400 Bad Request', 'application/json',
            '{"type":"error","error":{"type":"invalid_request_error","message":"decoy"}}');
    });
    exit 0;
}
serve($model, 'model.log', \&model);
