// Runs on plain Node (`pnpm test`), like the other src/lib tests.
import { test } from "node:test";
import assert from "node:assert/strict";
import { fileSize, pickInstallers, platformOf, sortForPlatform } from "./downloads.ts";

test("installers are labelled by platform from their extension", () => {
  assert.equal(platformOf("Quản lý chi tiêu_0.2.0_x64-setup.exe"), "windows");
  assert.equal(platformOf("app.MSI"), "windows");
  assert.equal(platformOf("quan-ly-chi-tieu_0.2.0_amd64.deb"), "linux");
  assert.equal(platformOf("quan-ly-chi-tieu_0.2.0_amd64.AppImage"), "linux");
  assert.equal(platformOf("notes.txt"), "other");
});

test("sizes read the Vietnamese way", () => {
  assert.equal(fileSize(900), "900 B");
  assert.equal(fileSize(2_962_216), "2,8 MB");
  assert.equal(fileSize(80 * 1024 * 1024), "80 MB");
  assert.equal(fileSize(15 * 1024), "15 KB");
});

test("the visitor's own platform comes first", () => {
  const files = [
    { name: "a.deb", size: 1 },
    { name: "b-setup.exe", size: 1 },
    { name: "c.AppImage", size: 1 },
  ];
  assert.deepEqual(
    sortForPlatform(files, "Mozilla/5.0 (Windows NT 10.0; Win64; x64)").map((f) => f.name),
    ["b-setup.exe", "a.deb", "c.AppImage"],
  );
  assert.deepEqual(
    sortForPlatform(files, "Mozilla/5.0 (X11; Linux x86_64)").map((f) => f.name),
    ["a.deb", "c.AppImage", "b-setup.exe"],
  );
});

test("the list offers one Windows and one Linux installer, the newest of each", () => {
  const files = [
    { name: "Quản lý chi tiêu_0.1.0_x64-setup.exe", size: 1 },
    { name: "Quản lý chi tiêu_0.2.0_x64-setup.exe", size: 2 },
    { name: "Quản lý chi tiêu_0.10.0_x64-setup.exe", size: 3 },
    { name: "Quản lý chi tiêu_0.10.0_amd64.deb", size: 4 },
    { name: "Quản lý chi tiêu_0.9.0_amd64.AppImage", size: 5 },
    { name: "Quản lý chi tiêu_0.10.0_amd64.AppImage", size: 6 },
    { name: "notes.txt", size: 7 },
  ];
  const windows = "Mozilla/5.0 (Windows NT 10.0; Win64; x64)";
  const linux = "Mozilla/5.0 (X11; Linux x86_64)";
  assert.deepEqual(
    pickInstallers(files, windows).map((f) => f.name),
    ["Quản lý chi tiêu_0.10.0_x64-setup.exe", "Quản lý chi tiêu_0.10.0_amd64.AppImage"],
  );
  assert.deepEqual(
    pickInstallers(files, linux).map((f) => f.name),
    ["Quản lý chi tiêu_0.10.0_amd64.AppImage", "Quản lý chi tiêu_0.10.0_x64-setup.exe"],
  );
});

test("a platform without its installer gets no row", () => {
  const ua = "Mozilla/5.0 (Windows NT 10.0; Win64; x64)";
  // A .deb alone is not offered: the Linux link is the AppImage.
  assert.deepEqual(
    pickInstallers([{ name: "app_0.2.0_amd64.deb", size: 1 }, { name: "a.txt", size: 1 }], ua),
    [],
  );
  assert.deepEqual(
    pickInstallers([{ name: "app.msi", size: 1 }], ua).map((f) => f.name),
    ["app.msi"],
  );
  assert.deepEqual(pickInstallers([], ua), []);
});
