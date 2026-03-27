import type {
  TypstMathRenderRequest,
  TypstMathRenderResult,
  TypstMathWorkerRequestMessage,
  TypstMathWorkerResponseMessage,
} from "./protocol";

class TypstMathRenderer {
  private readonly worker: Worker;
  private nextId = 1;
  private readonly pending = new Map<
    number,
    {
      resolve: (value: TypstMathRenderResult) => void;
      reject: (reason?: unknown) => void;
    }
  >();

  constructor() {
    this.worker = new Worker(new URL("./worker.ts", import.meta.url), {
      type: "module",
    });
    this.worker.onmessage = (
      event: MessageEvent<TypstMathWorkerResponseMessage>,
    ) => {
      const message = event.data;
      const pending = this.pending.get(message.id);
      if (pending == null) return;

      this.pending.delete(message.id);

      if (message.type === "success") {
        pending.resolve(message.result);
      } else {
        pending.reject(new Error(message.error));
      }
    };
    this.worker.onerror = (event) => {
      const error = event.error ?? new Error(event.message);
      for (const pending of this.pending.values()) {
        pending.reject(error);
      }
      this.pending.clear();
    };
  }

  render(request: TypstMathRenderRequest): Promise<TypstMathRenderResult> {
    const id = this.nextId++;

    return new Promise<TypstMathRenderResult>((resolve, reject) => {
      this.pending.set(id, { resolve, reject });

      const message: TypstMathWorkerRequestMessage = {
        id,
        type: "render",
        request,
      };
      this.worker.postMessage(message);
    });
  }
}

let singleton: TypstMathRenderer | null = null;

export function getTypstMathRenderer(): TypstMathRenderer {
  if (singleton == null) {
    singleton = new TypstMathRenderer();
  }
  return singleton;
}

export type { TypstMathRenderer };
