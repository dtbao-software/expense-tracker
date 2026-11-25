import { useEffect, useState } from "react";
import { Download } from "lucide-react";
import * as api from "@/lib/api";
import type { DownloadEntry } from "@/lib/api";
import { PLATFORM_LABEL, fileSize, pickInstallers, platformOf } from "@/lib/downloads";
import { Button } from "@/components/ui/button";

/**
 * One installer per platform (see `pickInstallers`), the visitor's own first; null while
 * loading, and never fetched when `enabled` is false.
 */
export function useDownloads(enabled = true) {
  const [files, setFiles] = useState<DownloadEntry[] | null>(null);
  const [error, setError] = useState("");

  useEffect(() => {
    if (!enabled) return;
    api
      .listDownloads()
      .then((list) => setFiles(pickInstallers(list, navigator.userAgent)))
      .catch((e) => setError(api.errorText(e)));
  }, [enabled]);

  return { files, error };
}

/**
 * The installers in Settings. With none on the server, only an administrator is
 * told where they go; anyone else just learns there is nothing to download yet.
 */
export default function Downloads({ isAdmin }: { isAdmin: boolean }) {
  const { files, error } = useDownloads();

  if (error) return <p className="text-sm text-danger">{error}</p>;
  if (files === null) return <p className="text-sm text-ink-muted">Đang tải danh sách…</p>;
  if (files.length === 0) {
    return isAdmin ? (
      <p className="text-sm text-ink-muted">
        Máy chủ chưa có bộ cài nào. Đặt bộ cài vào thư mục <code>downloads</code> cạnh máy chủ.
      </p>
    ) : (
      <p className="text-sm text-ink-muted">Chưa có bản cho máy tính để tải.</p>
    );
  }
  return <DownloadList files={files} />;
}

/** Each row is a plain link so the browser handles the download itself. */
export function DownloadList({ files }: { files: DownloadEntry[] }) {
  return (
    <ul className="-mx-2 space-y-0.5">
      {files.map((f) => (
        <li key={f.name} className="flex items-center gap-3 rounded-xl px-2 py-1.5">
          <div className="min-w-0 flex-1">
            <p className="truncate text-sm font-medium" title={f.name}>
              {PLATFORM_LABEL[platformOf(f.name)]}
            </p>
            <p className="truncate text-xs text-ink-muted">
              {f.name} · <span className="money">{fileSize(f.size)}</span>
            </p>
          </div>
          <Button asChild variant="secondary" size="sm">
            <a href={api.downloadUrl(f.name)} download aria-label={`Tải ${f.name}`}>
              <Download />
              Tải về
            </a>
          </Button>
        </li>
      ))}
    </ul>
  );
}
