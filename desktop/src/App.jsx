import React, { useState } from 'react';
import {
  FluentProvider,
  Tab,
  TabList,
  ToggleButton,
  Tooltip,
  webDarkTheme,
  webLightTheme,
} from '@fluentui/react-components';
import {
  DataBarVerticalRegular,
  DocumentArrowRightRegular,
  DocumentSearchRegular,
  FolderSearchRegular,
  WeatherMoonRegular,
  WeatherSunnyRegular,
} from '@fluentui/react-icons';
import { invoke } from '@tauri-apps/api/core';
import { open, save } from '@tauri-apps/plugin-dialog';
import InspectView from './components/InspectView';
import LibraryView from './components/LibraryView';
import InsightsView from './components/InsightsView';
import DiffView from './components/DiffView';

function joinPath(dir, rel) {
  const sep = dir.includes('\\') ? '\\' : '/';
  const cleanDir = dir.replace(/[\\/]+$/, '');
  const cleanRel = rel.replace(/[\\/]+/g, sep);
  return `${cleanDir}${sep}${cleanRel}`;
}

export default function App() {
  const [darkMode, setDarkMode] = useState(true);
  const [tab, setTab] = useState('inspect');
  const [status, setStatus] = useState('Ready');

  // Inspect state
  const [filePath, setFilePath] = useState('');
  const [inspection, setInspection] = useState(null);
  const [inspectLoading, setInspectLoading] = useState(false);
  const [inspectError, setInspectError] = useState('');

  // Library / Insights state
  const [folderPath, setFolderPath] = useState('');
  const [report, setReport] = useState(null);
  const [scanLoading, setScanLoading] = useState(false);
  const [scanError, setScanError] = useState('');
  const [filters, setFilters] = useState({
    minBpm: '',
    maxBpm: '',
    plugin: '',
    extOnly: false,
    sortBy: 'name',
  });

  // Diff state
  const [oldPath, setOldPath] = useState('');
  const [newPath, setNewPath] = useState('');
  const [diff, setDiff] = useState(null);
  const [diffLoading, setDiffLoading] = useState(false);
  const [diffError, setDiffError] = useState('');

  const runInspect = async (targetPath) => {
    setFilePath(targetPath);
    setInspectError('');
    setInspectLoading(true);
    try {
      const result = await invoke('inspect_file', { path: targetPath });
      setInspection(result);
      setStatus(`Inspected ${result.fileName}`);
    } catch (err) {
      setInspection(null);
      setInspectError(String(err));
      setStatus('Failed to read file');
    } finally {
      setInspectLoading(false);
    }
  };

  const handlePickFile = async () => {
    const selected = await open({
      multiple: false,
      title: 'Select FL Studio project',
      filters: [{ name: 'FL Studio Projects', extensions: ['flp', 'zip'] }],
    });
    if (typeof selected === 'string') {
      await runInspect(selected);
    }
  };

  const runScan = async (targetDir, nextFilters = filters) => {
    if (!targetDir) return;
    setFolderPath(targetDir);
    setScanError('');
    setScanLoading(true);
    try {
      const parsedMin = nextFilters.minBpm.trim() ? Number(nextFilters.minBpm) : null;
      const parsedMax = nextFilters.maxBpm.trim() ? Number(nextFilters.maxBpm) : null;
      const result = await invoke('scan_library', {
        dir: targetDir,
        minBpm: Number.isFinite(parsedMin) ? parsedMin : null,
        maxBpm: Number.isFinite(parsedMax) ? parsedMax : null,
        pluginQuery: nextFilters.plugin.trim() || null,
        extOnly: nextFilters.extOnly,
        sortBy: nextFilters.sortBy,
      });
      setReport(result);
      setStatus(`Scanned ${result.totalFound} project(s)`);
    } catch (err) {
      setReport(null);
      setScanError(String(err));
      setStatus('Scan failed');
    } finally {
      setScanLoading(false);
    }
  };

  const handlePickFolder = async () => {
    const selected = await open({
      directory: true,
      multiple: false,
      title: 'Select FL Studio projects folder',
    });
    if (typeof selected === 'string') {
      await runScan(selected);
      if (tab === 'inspect') setTab('library');
    }
  };

  const handleExport = async (format) => {
    if (!report?.projects?.length) return;
    const ext = format === 'md' ? 'md' : 'csv';
    const outputPath = await save({
      defaultPath: `flp-inspect-report.${ext}`,
      filters: [{ name: format.toUpperCase(), extensions: [ext] }],
    });
    if (!outputPath) return;
    try {
      await invoke('export_scan_report', {
        outputPath,
        format,
        items: report.projects,
      });
      setStatus(`Exported ${outputPath}`);
    } catch (err) {
      setScanError(String(err));
    }
  };

  const handleOpenProjectFromLibrary = async (item) => {
    if (!folderPath) return;
    const full = joinPath(folderPath, item.relativePath);
    setTab('inspect');
    await runInspect(full);
  };

  const handlePickDiffFile = async (which) => {
    const selected = await open({
      multiple: false,
      title: which === 'old' ? 'Select older project revision' : 'Select newer project revision',
      filters: [{ name: 'FL Studio Projects', extensions: ['flp', 'zip'] }],
    });
    if (typeof selected === 'string') {
      if (which === 'old') setOldPath(selected);
      else setNewPath(selected);
    }
  };

  const handleRunDiff = async () => {
    if (!oldPath || !newPath) return;
    setDiffError('');
    setDiffLoading(true);
    try {
      const result = await invoke('diff_files', { oldPath, newPath });
      setDiff(result);
      setStatus('Diff completed');
    } catch (err) {
      setDiff(null);
      setDiffError(String(err));
      setStatus('Diff failed');
    } finally {
      setDiffLoading(false);
    }
  };

  const handleCopyJson = async (data, label) => {
    if (!data) return;
    try {
      await navigator.clipboard.writeText(JSON.stringify(data, null, 2));
      setStatus(`Copied ${label} JSON to clipboard`);
    } catch {
      setStatus('Clipboard write failed');
    }
  };

  const handleReveal = async (targetPath) => {
    if (!targetPath) return;
    try {
      await invoke('reveal_path', { targetPath });
    } catch {
      setStatus('Could not open Explorer');
    }
  };

  return (
    <FluentProvider theme={darkMode ? webDarkTheme : webLightTheme}>
      <div className="app-shell">
        <header className="app-header">
          <div className="brand-group">
            <span className="brand-mark" aria-hidden="true">
              <svg width="14" height="14" viewBox="0 0 14 14" fill="none">
                <rect x="1.5" y="4.5" width="2.5" height="5" rx="0.8" fill="#ffffff" />
                <rect x="5.75" y="2" width="2.5" height="10" rx="0.8" fill="#ffffff" />
                <rect x="10" y="3.5" width="2.5" height="7" rx="0.8" fill="#ffffff" />
              </svg>
            </span>
            <span className="brand-title">flp-inspect</span>
          </div>

          <TabList selectedValue={tab} onTabSelect={(_, d) => setTab(String(d.value))} size="medium">
            <Tab value="inspect" icon={<DocumentSearchRegular />}>
              Inspect
            </Tab>
            <Tab value="library" icon={<FolderSearchRegular />}>
              Library
            </Tab>
            <Tab value="insights" icon={<DataBarVerticalRegular />}>
              Insights
            </Tab>
            <Tab value="diff" icon={<DocumentArrowRightRegular />}>
              Diff
            </Tab>
          </TabList>

          <div className="header-right">
            <Tooltip content={darkMode ? 'Switch to light theme' : 'Switch to dark theme'} relationship="label">
              <ToggleButton
                appearance="subtle"
                checked={!darkMode}
                icon={darkMode ? <WeatherSunnyRegular /> : <WeatherMoonRegular />}
                onClick={() => setDarkMode((v) => !v)}
                aria-label="Toggle theme"
              />
            </Tooltip>
          </div>
        </header>

        <main className="app-body">
          {tab === 'inspect' && (
            <InspectView
              inspection={inspection}
              filePath={filePath}
              loading={inspectLoading}
              error={inspectError}
              onPickFile={handlePickFile}
              onReveal={handleReveal}
              onCopyJson={() => handleCopyJson(inspection, 'inspection')}
            />
          )}

          {tab === 'library' && (
            <LibraryView
              folderPath={folderPath}
              report={report}
              loading={scanLoading}
              error={scanError}
              filters={filters}
              onFiltersChange={(patch) => setFilters((prev) => ({ ...prev, ...patch }))}
              onPickFolder={handlePickFolder}
              onRefresh={() => runScan(folderPath, filters)}
              onExport={handleExport}
              onOpenProject={handleOpenProjectFromLibrary}
            />
          )}

          {tab === 'insights' && (
            <InsightsView
              report={report}
              folderPath={folderPath}
              onPickFolder={handlePickFolder}
            />
          )}

          {tab === 'diff' && (
            <DiffView
              oldPath={oldPath}
              newPath={newPath}
              diff={diff}
              loading={diffLoading}
              error={diffError}
              onPickOld={() => handlePickDiffFile('old')}
              onPickNew={() => handlePickDiffFile('new')}
              onRunDiff={handleRunDiff}
              onCopyJson={() => handleCopyJson(diff, 'diff')}
            />
          )}
        </main>

        <footer className="app-footer">
          <span>{status}</span>
          <span className="mono-text">flp-inspect 0.4.0 · Read-only</span>
        </footer>
      </div>
    </FluentProvider>
  );
}
