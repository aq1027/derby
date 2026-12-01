// Trunk WASM initializer: drives the loading region and swaps it for a retry message on failure.
export default function derbyInitializer() {
  const message = () => document.getElementById("loading-message");
  const progress = () => document.getElementById("loading-progress");

  return {
    onStart() {
      document.body.classList.remove("failed");
    },
    onProgress({ current, total }) {
      const bar = progress();
      if (bar && total > 0) {
        bar.value = Math.min(current / total, 1);
      }
    },
    onSuccess() {
      document.body.classList.add("started");
    },
    onFailure(reason) {
      console.error("Derby failed to start", reason);
      document.body.classList.add("failed");
      const text = message();
      if (text) {
        text.textContent = "Derby could not start. Check your connection and try again.";
      }
      const retry = document.getElementById("retry");
      if (retry) {
        retry.hidden = false;
        retry.focus();
      }
    },
  };
}
