// The type of read.js, for the files in Ljós's dialect that call it.
export declare function read(url: string, done: (status: number, text: string) => void): void
export declare function write(url: string, text: string, done: (status: number) => void): void
