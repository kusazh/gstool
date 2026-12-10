// File contents stay on this device. No network requests are made here.
export function chooseFile(maxSize) {
  return new Promise((resolve, reject) => {
    const input = document.createElement("input");
    input.type = "file";
    input.hidden = true;
    input.setAttribute("aria-label", "选择存档、密码文本或 ROM 文件");
    document.body.append(input);
    const cleanup = () => input.remove();
    input.addEventListener("cancel", () => { cleanup(); resolve(null); }, { once: true });
    input.addEventListener("change", async () => {
      const file = input.files?.[0];
      cleanup();
      if (!file) { resolve(null); return; }
      if (file.size > maxSize) {
        reject(new Error(`文件过大（上限 ${maxSize / 1024 / 1024} MiB）。`));
        return;
      }
      try {
        resolve({ name: file.name, bytes: new Uint8Array(await file.arrayBuffer()) });
      } catch {
        reject(new Error("无法读取文件，请重新选择。"));
      }
    }, { once: true });
    input.click();
  });
}

export function downloadFile(name, bytes) {
  const blob = new Blob([bytes], { type: "application/octet-stream" });
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  document.body.append(link);
  link.click();
  link.remove();
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}
