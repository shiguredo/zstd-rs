// Emscripten 版 zstd のうち、wasm メモリも取得できる形で再輸出する。
//
// 公開 API の init は Module を返さないため、内部モジュールを直接使う。
// 0.0.28 の内部モジュールは、wasm を読み込む関数を渡して初期化する。
// compress / decompress / Module が同じモジュールインスタンスを参照するよう、
// ここで一括して読み込む。
import { initialize } from "@bokuweb-internal/module";

// Emscripten の wasm の場所。初期化とサイズ計測の両方で使う。
const emscriptenWasmUrl = new URL(
  "../node_modules/@bokuweb/zstd-wasm/dist/web/zstd.wasm",
  import.meta.url,
).href;

/// Emscripten の wasm を初期化する。
export async function init(): Promise<void> {
  await initialize(async () => {
    const response = await fetch(emscriptenWasmUrl);
    if (!response.ok) {
      throw new Error(`failed to load zstd.wasm: HTTP ${response.status}`);
    }
    return response.arrayBuffer();
  });
}

export { compress } from "@bokuweb-internal/compress";
export { decompress } from "@bokuweb-internal/decompress";
export { Module } from "@bokuweb-internal/module";
export { emscriptenWasmUrl as EMSCRIPTEN_WASM_URL };
