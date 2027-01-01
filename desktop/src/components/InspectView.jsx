import React from 'react';
import {
  Badge,
  Button,
  MessageBar,
  MessageBarBody,
  Spinner,
  Table,
  TableBody,
  TableCell,
  TableHeader,
  TableHeaderCell,
  TableRow,
} from '@fluentui/react-components';
import {
  CopyRegular,
  DocumentSearchRegular,
  FolderOpenRegular,
  WarningRegular,
} from '@fluentui/react-icons';
import logoUrl from '../assets/logo.png';

function formatBytes(bytes = 0) {
  if (!bytes) return '0 B';
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export default function InspectView({
  inspection,
  filePath,
  loading,
  error,
  onPickFile,
  onReveal,
  onCopyJson,
}) {
  return (
    <div className="view-stack">
      <div className="toolbar-row">
        <Button appearance="primary" icon={<DocumentSearchRegular />} onClick={onPickFile}>
          Open .flp or .zip
        </Button>
        {filePath && (
          <>
            <Button appearance="secondary" icon={<FolderOpenRegular />} onClick={() => onReveal(filePath)}>
              Show in Explorer
            </Button>
            <Button appearance="subtle" icon={<CopyRegular />} onClick={onCopyJson} disabled={!inspection}>
              Copy JSON
            </Button>
          </>
        )}
        <div className="toolbar-spacer" />
        {filePath && <span className="panel-sub mono-text truncate" style={{ maxWidth: 420 }}>{filePath}</span>}
      </div>

      {error && (
        <MessageBar intent="error">
          <MessageBarBody>{error}</MessageBarBody>
        </MessageBar>
      )}

      {loading ? (
        <div className="empty-state">
          <Spinner label="Reading project binary chunks..." />
        </div>
      ) : !inspection ? (
        <div className="empty-state">
          <img src={logoUrl} alt="" className="empty-logo" />
          <h3>Inspect an FL Studio project</h3>
          <p>
            Select a standalone <code>.flp</code> file or a Zipped Loop Package (<code>.zip</code>)
            to read tempo, FL version, plugins, and sample references without opening FL Studio.
          </p>
          <Button appearance="primary" onClick={onPickFile}>
            Choose project file
          </Button>
        </div>
      ) : (
        <>
          <div className="meta-grid">
            <div className="meta-cell">
              <span className="meta-label">Format</span>
              <span className="meta-value">{inspection.projectFormat.toUpperCase()}</span>
            </div>
            <div className="meta-cell">
              <span className="meta-label">Tempo</span>
              <span className="meta-value">
                {inspection.bpm != null ? `${inspection.bpm} BPM` : 'Unknown'}
              </span>
            </div>
            <div className="meta-cell">
              <span className="meta-label">FL Version</span>
              <span className="meta-value mono">{inspection.flVersion || 'Unknown'}</span>
            </div>
            <div className="meta-cell">
              <span className="meta-label">Resolution</span>
              <span className="meta-value">
                {inspection.ppq ? `${inspection.ppq} PPQ` : '-'}
              </span>
            </div>
            <div className="meta-cell">
              <span className="meta-label">Channels</span>
              <span className="meta-value">{inspection.channelCount ?? '-'}</span>
            </div>
            <div className="meta-cell">
              <span className="meta-label">File Size</span>
              <span className="meta-value">{formatBytes(inspection.fileSize)}</span>
            </div>
          </div>

          {inspection.externalSampleCount > 0 && (
            <MessageBar intent="warning">
              <MessageBarBody>
                <WarningRegular style={{ verticalAlign: -2, marginRight: 6 }} />
                {inspection.externalSampleCount} sample path(s) point outside the project directory
                and may show missing-file prompts on another computer.
              </MessageBarBody>
            </MessageBar>
          )}

          <div className="panel">
            <div className="panel-head">
              <h2 className="panel-title">Detected Plugins ({inspection.plugins.length})</h2>
              <span className="panel-sub mono-text">{inspection.parserMode}</span>
            </div>
            {inspection.plugins.length === 0 ? (
              <span className="panel-sub">No plugin names detected in this project.</span>
            ) : (
              <div className="chip-wrap">
                {inspection.plugins.map((plug) => (
                  <Badge key={plug} appearance="tint" color="brand" size="large">
                    {plug}
                  </Badge>
                ))}
              </div>
            )}
          </div>

          <div className="panel">
            <div className="panel-head">
              <h2 className="panel-title">
                Sample References ({inspection.samples.length})
              </h2>
              {inspection.embeddedFlpName && (
                <span className="panel-sub mono-text">ZIP entry: {inspection.embeddedFlpName}</span>
              )}
            </div>
            {inspection.samples.length === 0 ? (
              <span className="panel-sub">No audio sample references found.</span>
            ) : (
              <div className="table-scroll">
                <Table size="small" aria-label="Sample references">
                  <TableHeader>
                    <TableRow>
                      <TableHeaderCell style={{ width: 200 }}>File</TableHeaderCell>
                      <TableHeaderCell>Referenced Path</TableHeaderCell>
                      <TableHeaderCell style={{ width: 110 }}>Location</TableHeaderCell>
                    </TableRow>
                  </TableHeader>
                  <TableBody>
                    {inspection.samples.map((s) => (
                      <TableRow key={s.rawPath}>
                        <TableCell className="mono-text">{s.fileName}</TableCell>
                        <TableCell className="mono-text" style={{ opacity: 0.85 }}>
                          {s.rawPath}
                        </TableCell>
                        <TableCell>
                          <Badge
                            appearance="tint"
                            color={s.isExternal ? 'warning' : 'success'}
                          >
                            {s.isExternal ? 'External' : 'Local'}
                          </Badge>
                        </TableCell>
                      </TableRow>
                    ))}
                  </TableBody>
                </Table>
              </div>
            )}
          </div>
        </>
      )}
    </div>
  );
}
