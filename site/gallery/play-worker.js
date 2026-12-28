// Compile gallery input away from the page thread so large figures do not
// block editing, navigation, or status updates.
"use strict";

var wasm = null;

self.onmessage = function (event) {
  var message = event.data;
  if (message.type === "init") {
    instantiate(message.module);
  } else if (message.type === "compile" && wasm) {
    compile(message);
  }
};

function instantiate(module) {
  // These imports are pulled in by a transitive dependency. The compiler ABI
  // used here never calls the JavaScript interop paths.
  var stub = function () { return 0; };
  var ns = function () {
    return new Proxy({}, { get: function () { return stub; } });
  };
  WebAssembly.instantiate(module, {
    __wbindgen_placeholder__: ns(),
    __wbindgen_externref_xform__: ns()
  }).then(function (instance) {
    wasm = instance.exports;
    self.postMessage({ type: "ready" });
  }).catch(function (error) {
    self.postMessage({ type: "error", message: error.message });
  });
}

function compile(job) {
  var input = new TextEncoder().encode(job.text);
  var allocationLength = Math.max(input.length, 1);
  var ptr = wasm.hxs_alloc(allocationLength);
  if (!ptr) throw new Error("Memory allocation failed");
  new Uint8Array(wasm.memory.buffer, ptr, input.length).set(input);

  var dataText = typeof job.data === "string" ? job.data : "";
  var dataBytes = new TextEncoder().encode(dataText);
  var dataLength = dataBytes.length;
  var dataCap = Math.max(dataLength, 1);
  var dataPtr = 0;
  if (dataLength > 0) {
    dataPtr = wasm.hxs_alloc(dataCap);
    if (!dataPtr) {
      wasm.hxs_free(ptr, allocationLength);
      throw new Error("Memory allocation failed");
    }
    new Uint8Array(wasm.memory.buffer, dataPtr, dataLength).set(dataBytes);
  }

  var started = performance.now();
  var result;
  if (dataLength > 0) {
    if (job.traced) {
      result = wasm.hxs_compile_traced_with_data(ptr, input.length, dataPtr, dataLength);
    } else {
      result = wasm.hxs_compile_with_data(ptr, input.length, dataPtr, dataLength);
    }
  } else {
    result = job.traced
      ? wasm.hxs_compile_traced(ptr, input.length)
      : wasm.hxs_compile(ptr, input.length);
  }
  var elapsed = performance.now() - started;
  if (dataLength > 0) wasm.hxs_free(dataPtr, dataCap);
  wasm.hxs_free(ptr, allocationLength);
  if (!result) throw new Error("The compiler returned a null pointer");

  // Read the current buffer because WebAssembly memory may have grown.
  var length = new DataView(wasm.memory.buffer).getUint32(result, true);
  var json = new TextDecoder().decode(
    new Uint8Array(wasm.memory.buffer, result + 4, length)
  );
  wasm.hxs_free(result, 4 + length);
  self.postMessage({ type: "result", id: job.id, out: JSON.parse(json), ms: elapsed });
}
