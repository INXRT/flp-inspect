import React from 'react';
import {
  Badge,
  Button,
  MessageBar,
  MessageBarBody,
  ProgressBar,
  Table,
  TableBody,
  TableCell,
  TableHeader,
  TableHeaderCell,
  TableRow,
} from '@fluentui/react-components';
import { DataBarVerticalRegular, FolderOpenRegular } from '@fluentui/react-icons';

export default function InsightsView({ report, folderPath, onPickFolder }) {
  if (!report || !folderPath) {
    return (
      <div className="view-stack">
        <div className="empty-state">
          <DataBarVerticalRegular style={{ fontSize: 32 }} />
          <h3>Library insights</h3>
          <p>
            Scan an FL Studio projects folder to view tempo distribution, most-used plugins, FL
            Studio version counts, and an external sample audit.
          </p>
          <Button appearance="primary" icon={<FolderOpenRegular />} onClick={onPickFolder}>
            Select Projects Folder
          </Button>
        </div>
      </div>
    );
  }

  const bpm = report.bpmSummary || {};
  const maxBucket = Math.max(1, ...(bpm.buckets || []).map((b) => b.count));
  const total = Math.max(1, report.totalFound || 1);

  return (
    <div className="view-stack">
      <div className="meta-grid">
        <div className="meta-cell">
          <span className="meta-label">Total Projects</span>
          <span className="meta-value">{report.totalFound}</span>
        </div>
        <div className="meta-cell">
          <span className="meta-label">Tempo Range</span>
          <span className="meta-value">
            {bpm.minBpm != null ? `${bpm.minBpm}–${bpm.maxBpm}` : '-'}
          </span>
        </div>
        <div className="meta-cell">
          <span className="meta-label">Average BPM</span>
          <span className="meta-value">{bpm.meanBpm != null ? bpm.meanBpm.toFixed(1) : '-'}</span>
        </div>
        <div className="meta-cell">
          <span className="meta-label">Median BPM</span>
          <span className="meta-value">
            {bpm.medianBpm != null ? bpm.medianBpm.toFixed(1) : '-'}
          </span>
        </div>
        <div className="meta-cell">
          <span className="meta-label">Unique Plugins</span>
          <span className="meta-value">{report.plugins.length}</span>
        </div>
        <div className="meta-cell">
          <span className="meta-label">Projects w/ Ext WAVs</span>
          <span className="meta-value">{report.externalAudit.length}</span>
        </div>
      </div>

      <div className="two-col">
        <div className="panel">
          <h2 className="panel-title">BPM Distribution</h2>
          {bpm.countedProjects === 0 ? (
            <span className="panel-sub">No tempo metadata found in scanned projects.</span>
          ) : (
            <div className="bucket-list">
              {bpm.buckets.map((bucket) => (
                <div key={bucket.label} className="bucket-row">
                  <span className="mono-text">{bucket.label}</span>
                  <ProgressBar value={bucket.count / maxBucket} thickness="large" />
                  <span className="mono-text" style={{ textAlign: 'right' }}>
                    {bucket.count}
                  </span>
                </div>
              ))}
            </div>
          )}
        </div>

        <div className="panel">
          <h2 className="panel-title">FL Studio Versions</h2>
          {report.flVersions.length === 0 ? (
            <span className="panel-sub">No version strings detected.</span>
          ) : (
            <Table size="small" aria-label="FL Studio version counts">
              <TableHeader>
                <TableRow>
                  <TableHeaderCell>Version</TableHeaderCell>
                  <TableHeaderCell style={{ width: 90 }}>Projects</TableHeaderCell>
                  <TableHeaderCell style={{ width: 80 }}>Share</TableHeaderCell>
                </TableRow>
              </TableHeader>
              <TableBody>
                {report.flVersions.map((v) => (
                  <TableRow key={v.flVersion}>
                    <TableCell className="mono-text">{v.flVersion}</TableCell>
                    <TableCell className="mono-text">{v.projectCount}</TableCell>
                    <TableCell className="mono-text">
                      {((v.projectCount / total) * 100).toFixed(0)}%
                    </TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          )}
        </div>
      </div>

      <div className="panel">
        <h2 className="panel-title">Top Plugins</h2>
        {report.plugins.length === 0 ? (
          <span className="panel-sub">No plugins detected across scanned projects.</span>
        ) : (
          <div className="table-scroll">
            <Table size="small" aria-label="Plugin usage ranking">
              <TableHeader>
                <TableRow>
                  <TableHeaderCell>Plugin</TableHeaderCell>
                  <TableHeaderCell style={{ width: 100 }}>Projects</TableHeaderCell>
                  <TableHeaderCell style={{ width: 220 }}>Share</TableHeaderCell>
                </TableRow>
              </TableHeader>
              <TableBody>
                {report.plugins.slice(0, 25).map((p) => {
                  const pct = p.projectCount / total;
                  return (
                    <TableRow key={p.name}>
                      <TableCell>{p.name}</TableCell>
                      <TableCell className="mono-text">{p.projectCount}</TableCell>
                      <TableCell>
                        <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
                          <ProgressBar value={pct} style={{ flex: 1 }} />
                          <span className="mono-text" style={{ width: 42, textAlign: 'right' }}>
                            {(pct * 100).toFixed(0)}%
                          </span>
                        </div>
                      </TableCell>
                    </TableRow>
                  );
                })}
              </TableBody>
            </Table>
          </div>
        )}
      </div>

      <div className="panel">
        <div className="panel-head">
          <h2 className="panel-title">External Sample Audit</h2>
          <Badge appearance="tint" color={report.externalAudit.length > 0 ? 'warning' : 'success'}>
            {report.externalAudit.length > 0
              ? `${report.externalAudit.length} flagged`
              : 'All clean'}
          </Badge>
        </div>

        {report.externalAudit.length === 0 ? (
          <MessageBar intent="success">
            <MessageBarBody>
              Every scanned project keeps its audio references inside its project folder or zip.
            </MessageBarBody>
          </MessageBar>
        ) : (
          <div className="diff-list">
            {report.externalAudit.map((entry) => (
              <div key={entry.relativePath} className="audit-group">
                <div style={{ display: 'flex', justifyContent: 'space-between', gap: 8 }}>
                  <span className="mono-text" style={{ fontWeight: 600 }}>
                    {entry.relativePath}
                  </span>
                  <Badge appearance="tint" color="warning">
                    {entry.externalSamples.length} ext
                  </Badge>
                </div>
                <ul className="audit-paths">
                  {entry.externalSamples.map((s) => (
                    <li key={s}>{s}</li>
                  ))}
                </ul>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
