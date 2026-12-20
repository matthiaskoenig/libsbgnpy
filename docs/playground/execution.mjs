// Only one Python execution can be active. A pending edit replaces every older
// edit, even while Pyodide is still starting. Never display superseded results.
export class Execution {
  constructor(snapshot, update) {
    this.snapshot = snapshot;
    this.update = update;
  }
  revision = 0;
  active = null;
  pending = false;

  invalidate() {
    clearTimeout(this.timer);
    this.imagePort?.close();
    this.pending = false;
    this.revision++;
  }

  schedule(delay = 0) {
    this.invalidate();
    this.timer = setTimeout(() => {
      this.pending = true;
      this.pump();
    }, delay);
  }

  pump() {
    if (!this.pending || this.active !== null) return;
    this.pending = false;
    this.active = this.revision;
    this.update({status: this.worker ? "Running…" : "Loading Python and Rust…"});
    try {
      if (!this.worker) {
        const worker = new Worker(new URL("./worker.mjs", import.meta.url), {type: "module"});
        this.worker = worker;
        worker.onerror = event => {
          if (worker === this.worker) this.fail(event.message || "Could not start Python.");
        };
      }
      this.send(this.snapshot(), data => {
        if (!data.status) this.finish(data);
        else if (this.active === this.revision) this.update(data);
      });
    } catch (error) {
      this.fail(error.message);
    }
  }

  finish(message) {
    const current = this.active === this.revision;
    this.active = null;
    if (current) this.update(message);
    else this.update({superseded: true});
    this.pump();
  }

  fail(error) {
    this.worker?.terminate();
    this.worker = null;
    this.finish({error});
  }

  // Accept replies only through a private channel. Python code can call
  // postMessage itself and must never impersonate a completed run or download.
  send(request, done) {
    const {port1, port2} = new MessageChannel();
    const worker = this.worker;
    port1.onmessage = ({data}) => {
      if (!data.status) port1.close();
      if (worker === this.worker) done(data);
    };
    worker.postMessage(request, [port2]);
    return port1;
  }

  image(format, theme, done) {
    this.imagePort?.close();
    this.imagePort = this.send({format, theme}, done);
  }

  stop() {
    this.invalidate();
    this.worker?.terminate();
    this.worker = this.active = null;
  }
}
