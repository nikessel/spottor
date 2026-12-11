// A lock on a file, written the way no formatter leaves it.
import { open } from "node:fs/promises";

export interface Held {
  path: string;
  since: number;
}
export type Mode = "shared" | "exclusive";

export enum State {
  Free = 0,
  Held = 1,
}

export function acquire(path: string): Promise<Lock>;
export function acquire(path: string, mode: Mode): Promise<Lock>;
export async function acquire(path: string, mode: Mode = "exclusive") {
  const handle = await open(path, "wx");
  return new Lock(path, mode, handle);
}

export const release = async (lock: Lock) => {
  await lock.handle.close();
};
export let retries = 3,
  backoff = 0x10;

export class Lock {
  readonly "path": string;
  #since = Date.now();
  constructor(
    path: string,
    public mode: Mode,
    public handle: any,
  ) {
    this.path = path;
  }
  get held() {
    return this.handle !== null;
  }
  set held(v: boolean) {
    if (!v) {
      this.handle = null;
    }
  }
  describe(): string {
    return `lock on ${this.path} (${this.mode})`;
  }
}

export namespace Locks {
  export const all: Lock[] = [];
  export function count() {
    return all.length;
  }
}

export default function main() {
  return acquire("a");
}
