// Work beside the page: a worker computes one thing, sends it and ends, so
// the page stays responsive and the memory goes back at once. Where there
// is no worker the same work is done right here.
export interface Aside<T> {
  result: Promise<T>;
  // Not needed any more; the promise then stays open.
  cancel(): void;
}

export function aside<M, T>(make: () => Worker, message: M, here: () => Promise<T>): Aside<T> {
  let worker: Worker | null = null;
  let gone = false;
  const end = () => {
    worker?.terminate();
    worker = null;
  };
  const result = new Promise<T>((done, fail) => {
    const local = () => {
      end();
      if (!gone) here().then((r) => !gone && done(r), fail);
    };
    try {
      worker = make();
    } catch {
      local();
      return;
    }
    worker.onerror = local;
    worker.onmessage = (e: MessageEvent<T>) => {
      end();
      done(e.data);
    };
    worker.postMessage(message);
  });
  return {
    result,
    cancel() {
      gone = true;
      end();
    },
  };
}
