// The cutting solvers' web worker (docs/model/packing.md#in-skraft): solves the diagrams the UI
// posts, one at a time. In: { id, problem, bytes }. Out: { id, bytes } with the answer,
// { id, failed } when the solver trapped (a panic) or could not be loaded. A diagram given up is
// stopped by the UI terminating this worker.
import init, { run } from "./packing/skraft_packing_worker.js";

const ready = init().then(
  () => null,
  (err) => String(err),
);

self.onmessage = async (event) => {
  const { id, problem, bytes } = event.data;
  const failed = await ready;
  if (failed !== null) {
    self.postMessage({ id, failed });
    return;
  }
  try {
    const out = run(problem, new Uint8Array(bytes));
    self.postMessage({ id, bytes: out.buffer }, [out.buffer]);
  } catch (err) {
    self.postMessage({ id, failed: String(err) });
  }
};
