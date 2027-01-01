import React from 'react';
import {
  Badge,
  Button,
  Input,
  MessageBar,
  MessageBarBody,
  Spinner,
} from '@fluentui/react-components';
import {
  CopyRegular,
  DocumentArrowRightRegular,
  FolderOpenRegular,
} from '@fluentui/react-icons';

export default function DiffView({
  oldPath,
  newPath,
  diff,
  loading,
  error,
  onPickOld,
  onPickNew,
  onRunDiff,
  onCopyJson,
}) {
  const bpmChanged =
    diff && diff.bpmFrom != null && diff.bpmTo != null && Math.abs(diff.bpmFrom - diff.bpmTo) > 0.01;

  return (
    <div className="view-stack">
      <div className="panel">
        <h2 className="panel-title">Compare Two Revisions</h2>
        <div className="diff-pickers">
          <div className="field-group">
            <span className="field-label">Old project (.flp / .zip)</span>
            <div style={{ display: 'flex', gap: 6 }}>
              <Input readOnly value={oldPath} placeholder="Select older revision..." style={{ flex: 1 }} />
              <Button icon={<FolderOpenRegular />} onClick={onPickOld}>
                Browse
              </Button>
            </div>
          </div>

          <div className="field-group">
            <span className="field-label">New project (.flp / .zip)</span>
            <div style={{ display: 'flex', gap: 6 }}>
              <Input readOnly value={newPath} placeholder="Select newer revision..." style={{ flex: 1 }} />
              <Button icon={<FolderOpenRegular />} onClick={onPickNew}>
                Browse
              </Button>
            </div>
          </div>

          <Button
            appearance="primary"
            icon={<DocumentArrowRightRegular />}
            disabled={!oldPath || !newPath || loading}
            onClick={onRunDiff}
          >
            Compare
          </Button>
        </div>
      </div>

      {error && (
        <MessageBar intent="error">
          <MessageBarBody>{error}</MessageBarBody>
        </MessageBar>
      )}

      {loading ? (
        <div className="empty-state">
          <Spinner label="Comparing revisions..." />
        </div>
      ) : !diff ? (
        <div className="empty-state">
          <DocumentArrowRightRegular style={{ fontSize: 32 }} />
          <h3>Diff two FL Studio saves</h3>
          <p>
            Pick an older and newer <code>.flp</code> or <code>.zip</code> file to inspect BPM
            changes, added or removed plugins, and sample changes.
          </p>
        </div>
      ) : (
        <>
          <div className="panel">
            <div className="panel-head">
              <div>
                <h2 className="panel-title">{diff.summary}</h2>
                {bpmChanged && (
                  <span className="panel-sub mono-text">
                    Tempo changed: {diff.bpmFrom} BPM to {diff.bpmTo} BPM
                  </span>
                )}
              </div>
              <Button appearance="subtle" icon={<CopyRegular />} onClick={onCopyJson}>
                Copy JSON
              </Button>
            </div>
          </div>

          <div className="two-col">
            <div className="panel">
              <h2 className="panel-title">Plugins</h2>
              {diff.addedPlugins.length === 0 && diff.removedPlugins.length === 0 ? (
                <span className="panel-sub">No plugin changes detected.</span>
              ) : (
                <div className="diff-list">
                  {diff.addedPlugins.map((p) => (
                    <div key={`add-${p}`} className="diff-item">
                      <Badge appearance="tint" color="success">
                        Added
                      </Badge>
                      <span>{p}</span>
                    </div>
                  ))}
                  {diff.removedPlugins.map((p) => (
                    <div key={`rem-${p}`} className="diff-item">
                      <Badge appearance="tint" color="danger">
                        Removed
                      </Badge>
                      <span>{p}</span>
                    </div>
                  ))}
                </div>
              )}
            </div>

            <div className="panel">
              <h2 className="panel-title">Samples</h2>
              {diff.addedSamples.length === 0 && diff.removedSamples.length === 0 ? (
                <span className="panel-sub">No sample reference changes detected.</span>
              ) : (
                <div className="diff-list">
                  {diff.addedSamples.map((s) => (
                    <div key={`add-${s}`} className="diff-item">
                      <Badge appearance="tint" color="success">
                        Added
                      </Badge>
                      <span className="mono-text">{s}</span>
                    </div>
                  ))}
                  {diff.removedSamples.map((s) => (
                    <div key={`rem-${s}`} className="diff-item">
                      <Badge appearance="tint" color="danger">
                        Removed
                      </Badge>
                      <span className="mono-text">{s}</span>
                    </div>
                  ))}
                </div>
              )}
            </div>
          </div>
        </>
      )}
    </div>
  );
}
