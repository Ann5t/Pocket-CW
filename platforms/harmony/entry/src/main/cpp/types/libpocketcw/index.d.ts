export const start: (w: number, h: number, data: string, seed: number) => boolean;
export const touch: (kind: number, x: number, y: number, now: number) => number;
export const input: (key: string, now: number) => number;
export const snapshot: (kind: number) => string;
export const draw: (data: ArrayBuffer) => boolean;
