# One clock, several observations

[简体中文](README.zh-CN.md) · [World](life.ontog) · [Publication](broadcast.ontog) · [Open locally](life.html) · [0003](../../docs/0003-storage-access-and-computation.md)

A running experiment in OntoG. The horizontal line at generation 0 returns at generation 2. The two boards have equal contents and different histories. Conversely, the string in the terminal and the bytes in a mapped slot can refer to the same publication. Use the generation within one run to compare them. A live count of three alone cannot distinguish horizontal from vertical.

## Try it

Open `life.html` directly in a browser to step, edit cells, inspect neighbors and export an OntoG module. Remove the sentence for a live cell with two live neighbors and watch the center of the line. The offline page embeds the supplied source. To observe the server instead, run from the spec repository root on macOS or Linux with Python 3.10+ and open [the local page](http://127.0.0.1:8765/).

~~~sh
python3 -B research/cells/live.py --port 8765 --out demo
~~~

Use a fresh directory. Omit both options to get a temporary directory and free port, reported on stderr. The default wait is half a second. Use Ctrl+C to stop, or `--steps 10` for generations 0 through 10. In another terminal, from the same directory, try each command separately.

~~~sh
python3 -B research/cells/live.py --read demo/state.map
cat demo/latest.json
curl -s http://127.0.0.1:8765/latest.json
curl -N http://127.0.0.1:8765/events
~~~

### What reaches each observer

| Destination | Observation | Delivery |
| --- | --- | --- |
| stdout | generation and slash-separated rows | one line per publication |
| `state.map` | JSON | read the active slot under a shared lock |
| `latest.json` | JSON | replace one file in the output directory |
| `/latest.json` | JSON | read the newest published event on demand |
| `/events` | JSON in a server-sent event | initially the latest, then follow the stream |
| `/` | previous and current observations | render received boards, with a separate local sandbox |

Example payload for generation 1

~~~json
{"generation":1,"rows":[".....","..O..","..O..","..O..","....."],"live":3}
~~~

The loop constructs a candidate using the old board throughout. A second traversal distributes contributions from each cell and checks the proposed board. Both use the same decoded rule. The [publication protocol](../storage/storage.ontog) checks the base is still current before publishing. No observer advances the world or draws another sample. The example is deterministic.

The host serializes a snapshot once. A file-backed shared mapping holds a selector byte and two 64 KiB slots. Each contains a four-byte big-endian length and up to 65,532 payload bytes. The writer holds an exclusive lock, fills the inactive slot and flips the selector. A reader copies bytes before releasing its lock. The mapping, disk, event history and terminal advance in sequence. Compare by generation, since observers can lag. Disk, locks and stdout can delay the clock. There is no coordinated commit across destinations or crash durability guarantee.

The server listens on loopback. Each subscriber reads from a bounded history independently. To resume, send `Last-Event-ID: N` within the same run. If the next generation has fallen outside the last 32, a `reset` carries the latest complete snapshot. The next `frame` resumes there. There is no permanent log or cross-restart identity. Reopen the page after a restart. Local edits in the browser never write to the server.

## Language boundary

The module specifies the mask, initial state, exterior, default and three sentences. The sentence header and dictionaries give exact matches. The other module selects a closed cycle and supported destinations. The Python host supplies the finite grid traversal, checker, scheduling and I/O. The browser has its own small reader for the supplied layout. The schemas are experimental and WD1 is unchanged. This prototype does not run through the upstream Rust engine.

### Two related applications

[Two cells](../qingdai/qingdai.ontog) exchange a quarter of their temperature difference at equal heat capacity. Four sum/product constraints compute a step. A separate relation checks conservation. The sequence is (28,12), (24,16), (22,18), (21,19). A fourth transfer would require 0.5, outside this positive-integer profile. The last snapshot survives.

~~~sh
python3 -B research/qingdai/run.py research/qingdai/qingdai.ontog west=28 east=12 --steps 3
~~~

[S1](../../lsp/s1/editor.ontog) uses the same publication protocol for an editor buffer. Configure a client to run `python3 -B /absolute/path/to/spec/lsp/s1/server.py` over stdio for `*.ontog`. Its static views cover symbols, local definitions, hover, highlights, role completion and unfinished-source diagnostics. An edit batch is applied in order using UTF-16 positions. The reader reparses the full Unicode buffer and checks lossless reconstruction. A rejected range keeps the last readable snapshot and requires full replacement or reopening. The reader covers a subset of [S0](../../lsp/README.md). It neither opens document URIs nor runs the edited program.

### Repeat the checks

~~~sh
python3 -B research/cells/test_cells.py
python3 -B research/cells/test_live.py
python3 -B research/qingdai/test_step.py
python3 -B lsp/s1/test_server.py
~~~

These include the 512 binary 3×3 boards, an in-place counterexample, a real loopback stream with short and long interruptions, 4,096 ordered temperature inputs and LSP messages for two documents. The paused-client test covers a 40-generation gap. It is not a TCP saturation test.
