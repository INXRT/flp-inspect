import React from 'react';
import {
  Badge,
  Button,
  Dropdown,
  Input,
  MessageBar,
  MessageBarBody,
  Option,
  Spinner,
  Switch,
  Table,
  TableBody,
  TableCell,
  TableHeader,
  TableHeaderCell,
  TableRow,
} from '@fluentui/react-components';
import {
  ArrowDownloadRegular,
  FolderOpenRegular,
  FolderSearchRegular,
} from '@fluentui/react-icons';

function formatBytes(bytes = 0) {
  if (!bytes) return '0 B';
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export default function LibraryView({
  folderPath,
  report,
  loading,
  error,
  filters,
  onFiltersChange,
  onPickFolder,
  onRefresh,
  onExport,
  onOpenProject,
}) {
  const projects = report?.projects || [];

  return (
    <div className="view-stack">
      <div className="toolbar-row">
        <Button appearance="primary" icon={<FolderOpenRegular />} onClick={onPickFolder}>
          Select Projects Folder
        </Button>
        {folderPath && (
          <>
            <Button appearance="secondary" onClick={onRefresh} disabled={loading}>
              Rescan
            </Button>
            <Button
              appearance="subtle"
              icon={<ArrowDownloadRegular />}
              onClick={() => onExport('csv')}
              disabled={projects.length === 0}
            >
              Export CSV
            </Button>
            <Button
              appearance="subtle"
              icon={<ArrowDownloadRegular />}
              onClick={() => onExport('md')}
              disabled={projects.length === 0}
            >
              Export Markdown
            </Button>
          </>
        )}
        <div className="toolbar-spacer" />
        {folderPath && (
          <span className="panel-sub mono-text truncate" style={{ maxWidth: 340 }}>
            {folderPath}
          </span>
        )}
      </div>

      {error && (
        <MessageBar intent="error">
          <MessageBarBody>{error}</MessageBarBody>
        </MessageBar>
      )}

      {folderPath && (
        <div className="panel">
          <div className="filter-grid">
            <div className="field-group">
              <span className="field-label">Min BPM</span>
              <Input
                type="number"
                size="small"
                style={{ width: 92 }}
                placeholder="Any"
                value={filters.minBpm}
                onChange={(_, d) => onFiltersChange({ minBpm: d.value })}
              />
            </div>
            <div className="field-group">
              <span className="field-label">Max BPM</span>
              <Input
                type="number"
                size="small"
                style={{ width: 92 }}
                placeholder="Any"
                value={filters.maxBpm}
                onChange={(_, d) => onFiltersChange({ maxBpm: d.value })}
              />
            </div>
            <div className="field-group">
              <span className="field-label">Plugin filter</span>
              <Input
                size="small"
                style={{ width: 180 }}
                placeholder="e.g. Serum, Pro-Q"
                value={filters.plugin}
                onChange={(_, d) => onFiltersChange({ plugin: d.value })}
              />
            </div>
            <div className="field-group">
              <span className="field-label">Sort by</span>
              <Dropdown
                size="small"
                style={{ minWidth: 120 }}
                value={
                  filters.sortBy === 'bpm'
                    ? 'BPM'
                    : filters.sortBy === 'size'
                    ? 'Size'
                    : filters.sortBy === 'plugins'
                    ? 'Plugins'
                    : 'Name'
                }
                selectedOptions={[filters.sortBy]}
                onOptionSelect={(_, d) => onFiltersChange({ sortBy: d.optionValue || 'name' })}
              >
                <Option value="name">Name</Option>
                <Option value="bpm">BPM</Option>
                <Option value="size">Size</Option>
                <Option value="plugins">Plugins</Option>
              </Dropdown>
            </div>
            <Switch
              label="External samples only"
              checked={filters.extOnly}
              onChange={(_, d) => onFiltersChange({ extOnly: d.checked })}
            />
            <div className="toolbar-spacer" />
            <Button appearance="primary" size="small" onClick={onRefresh} disabled={loading}>
              Apply
            </Button>
          </div>
        </div>
      )}

      {loading ? (
        <div className="empty-state">
          <Spinner label="Scanning FL Studio projects folder (skipping Backup/)..." />
        </div>
      ) : !folderPath ? (
        <div className="empty-state">
          <FolderSearchRegular style={{ fontSize: 32 }} />
          <h3>Scan a projects folder</h3>
          <p>
            Recursively finds all <code>.flp</code> files and FL Studio <code>.zip</code> loop
            packages while ignoring <code>Backup/</code> folders and unrelated zip archives.
          </p>
          <Button appearance="primary" onClick={onPickFolder}>
            Choose folder
          </Button>
        </div>
      ) : (
        <div className="panel">
          <div className="panel-head">
            <h2 className="panel-title">
              Projects ({projects.length}
              {report?.totalFound !== projects.length ? ` of ${report?.totalFound}` : ''})
            </h2>
            <span className="panel-sub">Click any row to inspect full details</span>
          </div>

          {projects.length === 0 ? (
            <span className="panel-sub">No projects match the current filters.</span>
          ) : (
            <div className="table-scroll">
              <Table size="small" aria-label="Scanned FL Studio projects">
                <TableHeader>
                  <TableRow>
                    <TableHeaderCell>Project</TableHeaderCell>
                    <TableHeaderCell style={{ width: 68 }}>Fmt</TableHeaderCell>
                    <TableHeaderCell style={{ width: 88 }}>BPM</TableHeaderCell>
                    <TableHeaderCell style={{ width: 84 }}>Plugins</TableHeaderCell>
                    <TableHeaderCell style={{ width: 96 }}>Size</TableHeaderCell>
                    <TableHeaderCell style={{ width: 108 }}>Ext WAVs</TableHeaderCell>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {projects.map((item) => {
                    const info = item.inspection;
                    return (
                      <TableRow
                        key={item.relativePath}
                        className="clickable-row"
                        onClick={() => onOpenProject(item)}
                      >
                        <TableCell className="mono-text">{item.relativePath}</TableCell>
                        <TableCell>
                          <Badge appearance="outline" color="informative">
                            {info.projectFormat.toUpperCase()}
                          </Badge>
                        </TableCell>
                        <TableCell className="mono-text">
                          {info.bpm != null ? info.bpm.toFixed(1) : '-'}
                        </TableCell>
                        <TableCell className="mono-text">{info.plugins.length}</TableCell>
                        <TableCell className="mono-text">{formatBytes(info.fileSize)}</TableCell>
                        <TableCell>
                          {info.externalSampleCount > 0 ? (
                            <Badge appearance="tint" color="warning">
                              {info.externalSampleCount} ext
                            </Badge>
                          ) : (
                            <Badge appearance="tint" color="success">
                              Clean
                            </Badge>
                          )}
                        </TableCell>
                      </TableRow>
                    );
                  })}
                </TableBody>
              </Table>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
