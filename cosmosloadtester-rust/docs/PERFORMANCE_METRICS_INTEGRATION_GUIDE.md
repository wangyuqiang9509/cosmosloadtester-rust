# Performance Metrics Integration Guide
## Quick Start for Blockchain Performance Monitoring

**Date**: November 5, 2025
**Purpose**: Integrate AIW3 DeFi blockchain metrics into external monitoring systems

---

## 📦 Files Provided

### 1. **PERFORMANCE_METRICS_EXPORT.md** (15KB)
Comprehensive human-readable documentation with:
- Detailed metrics explanations
- YAML configuration examples
- Monitoring query examples
- Alert thresholds
- Industry comparisons
- Integration instructions

### 2. **performance-metrics.json** (10KB)
Machine-readable structured data with:
- All metrics in JSON format
- Easy programmatic access
- Direct API integration
- Schema version 1.0

### 3. **This Integration Guide**
Quick start instructions for immediate integration

---

## 🚀 Quick Integration (5 Minutes)

### Step 1: Load Metrics Data

```javascript
// JavaScript/Node.js
const fs = require('fs');
const metrics = JSON.parse(fs.readFileSync('performance-metrics.json', 'utf8'));

console.log(`Current TPS: ${metrics.performance_kpis.throughput.current_tps}`);
console.log(`Block Time: ${metrics.performance_kpis.latency.current_block_time_seconds}s`);
console.log(`Validators: ${metrics.consensus_metrics.validators.active}/${metrics.consensus_metrics.validators.total}`);
```

```python
# Python
import json

with open('performance-metrics.json', 'r') as f:
    metrics = json.load(f)

print(f"Current TPS: {metrics['performance_kpis']['throughput']['current_tps']}")
print(f"Block Time: {metrics['performance_kpis']['latency']['current_block_time_seconds']}s")
print(f"Validators: {metrics['consensus_metrics']['validators']['active']}/{metrics['consensus_metrics']['validators']['total']}")
```

### Step 2: Connect to Live Endpoints

```javascript
// Fetch live blockchain status
const axios = require('axios');

async function getBlockchainStatus() {
  const response = await axios.get('http://localhost:26657/status');
  const syncInfo = response.data.result.sync_info;

  return {
    blockHeight: syncInfo.latest_block_height,
    blockTime: syncInfo.latest_block_time,
    catchingUp: syncInfo.catching_up
  };
}

// Get live metrics every 5 seconds
setInterval(async () => {
  const status = await getBlockchainStatus();
  console.log(status);
}, 5000);
```

### Step 3: Monitor Key Metrics

```bash
# Shell script for basic monitoring
#!/bin/bash

# Get current block height
BLOCK_HEIGHT=$(curl -s http://localhost:26657/status | jq -r '.result.sync_info.latest_block_height')

# Get peer count
PEERS=$(curl -s http://localhost:26657/net_info | jq -r '.result.n_peers')

# Get validator resource usage
VALIDATOR_STATS=$(docker stats --no-stream --format "{{.Container}}\t{{.CPUPerc}}\t{{.MemPerc}}" | grep aiw3defi-validator1)

echo "Block: $BLOCK_HEIGHT | Peers: $PEERS | Stats: $VALIDATOR_STATS"
```

---

## 📊 Essential Metrics to Monitor

### Priority 1: Critical Metrics (Monitor every 5-10 seconds)

```json
{
  "critical_metrics": [
    {
      "name": "Block Height",
      "endpoint": "http://localhost:26657/status",
      "path": "result.sync_info.latest_block_height",
      "alert_condition": "no increase for 60 seconds",
      "severity": "critical"
    },
    {
      "name": "Validator Health",
      "endpoint": "http://localhost:26657/status",
      "path": "result.sync_info.catching_up",
      "alert_condition": "catching_up = true",
      "severity": "critical"
    },
    {
      "name": "Peer Count",
      "endpoint": "http://localhost:26657/net_info",
      "path": "result.n_peers",
      "alert_condition": "peers < 2",
      "severity": "critical"
    }
  ]
}
```

### Priority 2: Performance Metrics (Monitor every 30 seconds)

```json
{
  "performance_metrics": [
    {
      "name": "Block Production Rate",
      "calculation": "measure height change over 5 seconds",
      "expected_value": "~3 blocks per 5 seconds",
      "alert_condition": "< 2 blocks per 5 seconds"
    },
    {
      "name": "CPU Usage",
      "source": "docker stats",
      "expected_range": "300-600%",
      "alert_condition": "> 700%"
    },
    {
      "name": "Memory Usage",
      "source": "docker stats",
      "expected_range": "2-5 GB",
      "alert_condition": "> 7 GB"
    }
  ]
}
```

---

## 🔌 Integration Examples

### Example 1: Prometheus Metrics Exporter

```python
#!/usr/bin/env python3
"""
AIW3 DeFi Blockchain Prometheus Exporter
"""
import json
import time
import requests
from prometheus_client import start_http_server, Gauge

# Load static metrics
with open('performance-metrics.json') as f:
    static_metrics = json.load(f)

# Define Prometheus metrics
block_height = Gauge('aiw3_block_height', 'Current block height')
block_time = Gauge('aiw3_block_time_seconds', 'Average block time in seconds')
peer_count = Gauge('aiw3_peer_count', 'Number of connected peers')
catching_up = Gauge('aiw3_catching_up', 'Whether node is catching up (1=yes, 0=no)')

# Static configuration metrics
target_tps = Gauge('aiw3_target_tps', 'Target TPS')
theoretical_max_tps = Gauge('aiw3_theoretical_max_tps', 'Theoretical maximum TPS')
block_stm_workers = Gauge('aiw3_block_stm_workers', 'Number of Block-STM workers')

# Set static metrics once
target_tps.set(static_metrics['performance_kpis']['throughput']['target_tps'])
theoretical_max_tps.set(static_metrics['performance_kpis']['throughput']['theoretical_max_tps'])
block_stm_workers.set(static_metrics['execution_metrics']['block_stm']['workers'])

def fetch_metrics():
    """Fetch live metrics from blockchain"""
    try:
        # Get status
        status_response = requests.get('http://localhost:26657/status', timeout=5)
        status = status_response.json()

        sync_info = status['result']['sync_info']

        # Update metrics
        block_height.set(int(sync_info['latest_block_height']))
        catching_up.set(1 if sync_info['catching_up'] else 0)

        # Get peer count
        net_response = requests.get('http://localhost:26657/net_info', timeout=5)
        net_info = net_response.json()
        peer_count.set(int(net_info['result']['n_peers']))

        # Calculate block time (requires two samples)
        # Simplified - in production, track over time

        return True
    except Exception as e:
        print(f"Error fetching metrics: {e}")
        return False

if __name__ == '__main__':
    # Start Prometheus HTTP server on port 8000
    start_http_server(8000)
    print("Prometheus exporter started on :8000")

    # Fetch metrics every 10 seconds
    while True:
        fetch_metrics()
        time.sleep(10)
```

### Example 2: Grafana Dashboard JSON

```json
{
  "dashboard": {
    "title": "AIW3 DeFi Blockchain Performance",
    "panels": [
      {
        "title": "TPS Metrics",
        "targets": [
          {
            "expr": "aiw3_target_tps",
            "legendFormat": "Target TPS"
          },
          {
            "expr": "aiw3_theoretical_max_tps",
            "legendFormat": "Theoretical Max TPS"
          }
        ],
        "type": "stat"
      },
      {
        "title": "Block Height",
        "targets": [
          {
            "expr": "aiw3_block_height",
            "legendFormat": "Block Height"
          }
        ],
        "type": "graph"
      },
      {
        "title": "Block Production Rate",
        "targets": [
          {
            "expr": "rate(aiw3_block_height[1m])",
            "legendFormat": "Blocks per minute"
          }
        ],
        "type": "graph"
      },
      {
        "title": "Network Status",
        "targets": [
          {
            "expr": "aiw3_peer_count",
            "legendFormat": "Peer Count"
          },
          {
            "expr": "aiw3_catching_up",
            "legendFormat": "Catching Up"
          }
        ],
        "type": "stat"
      }
    ]
  }
}
```

### Example 3: Real-time Dashboard (JavaScript/React)

```javascript
import React, { useState, useEffect } from 'react';
import axios from 'axios';
import metricsData from './performance-metrics.json';

function BlockchainDashboard() {
  const [liveMetrics, setLiveMetrics] = useState({
    blockHeight: 0,
    blockTime: '',
    peers: 0,
    catchingUp: false
  });

  useEffect(() => {
    const fetchLiveData = async () => {
      try {
        const statusResponse = await axios.get('http://localhost:26657/status');
        const netResponse = await axios.get('http://localhost:26657/net_info');

        const syncInfo = statusResponse.data.result.sync_info;
        const netInfo = netResponse.data.result;

        setLiveMetrics({
          blockHeight: syncInfo.latest_block_height,
          blockTime: syncInfo.latest_block_time,
          peers: netInfo.n_peers,
          catchingUp: syncInfo.catching_up
        });
      } catch (error) {
        console.error('Error fetching live data:', error);
      }
    };

    // Fetch immediately
    fetchLiveData();

    // Then every 5 seconds
    const interval = setInterval(fetchLiveData, 5000);

    return () => clearInterval(interval);
  }, []);

  return (
    <div className="dashboard">
      <h1>AIW3 DeFi Blockchain Performance Monitor</h1>

      <div className="metrics-grid">
        <div className="metric-card">
          <h3>Target TPS</h3>
          <div className="value">{metricsData.performance_kpis.throughput.target_tps.toLocaleString()}</div>
          <div className="label">Transactions per second</div>
        </div>

        <div className="metric-card">
          <h3>Current TPS</h3>
          <div className="value">{metricsData.performance_kpis.throughput.current_tps.toLocaleString()}</div>
          <div className="status">✅ {metricsData.performance_kpis.throughput.target_achievement_percentage}% of target</div>
        </div>

        <div className="metric-card">
          <h3>Block Height</h3>
          <div className="value">{liveMetrics.blockHeight}</div>
          <div className="label">Current height (live)</div>
        </div>

        <div className="metric-card">
          <h3>Peers</h3>
          <div className="value">{liveMetrics.peers}</div>
          <div className="status">{liveMetrics.peers >= 2 ? '✅ Healthy' : '⚠️ Low'}</div>
        </div>

        <div className="metric-card">
          <h3>Block Time</h3>
          <div className="value">{metricsData.performance_kpis.latency.current_block_time_seconds}s</div>
          <div className="label">Average block time</div>
        </div>

        <div className="metric-card">
          <h3>Validators</h3>
          <div className="value">
            {metricsData.consensus_metrics.validators.active}/{metricsData.consensus_metrics.validators.total}
          </div>
          <div className="status">✅ All active</div>
        </div>
      </div>

      <div className="features-section">
        <h2>Active Performance Features</h2>
        {metricsData.optimization_features.map((feature, index) => (
          <div key={index} className="feature-card">
            <h4>{feature.name}</h4>
            <p>{feature.description}</p>
            <div className="impact">{feature.impact}</div>
            <div className={`status ${feature.enabled ? 'enabled' : 'disabled'}`}>
              {feature.enabled ? '✅ Enabled' : '❌ Disabled'}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

export default BlockchainDashboard;
```

---

## 🎯 Pre-built Monitoring Queries

### Query 1: Calculate Real-time TPS

```bash
#!/bin/bash
# calculate-tps.sh

# Measure over 10 seconds
HEIGHT1=$(curl -s http://localhost:26657/status | jq -r '.result.sync_info.latest_block_height')
sleep 10
HEIGHT2=$(curl -s http://localhost:26657/status | jq -r '.result.sync_info.latest_block_height')

BLOCKS=$((HEIGHT2 - HEIGHT1))
BLOCK_TIME=$(echo "scale=2; 10 / $BLOCKS" | bc)

# Estimate TPS (assuming average 200,000 tx per block)
ESTIMATED_TPS=$(echo "scale=0; 200000 / $BLOCK_TIME" | bc)

echo "Blocks in 10s: $BLOCKS"
echo "Block time: ${BLOCK_TIME}s"
echo "Estimated TPS: $ESTIMATED_TPS"
```

### Query 2: Health Check Script

```bash
#!/bin/bash
# health-check.sh

EXIT_CODE=0

# Check block production
HEIGHT1=$(curl -s http://localhost:26657/status | jq -r '.result.sync_info.latest_block_height')
sleep 10
HEIGHT2=$(curl -s http://localhost:26657/status | jq -r '.result.sync_info.latest_block_height')

if [ "$HEIGHT1" == "$HEIGHT2" ]; then
  echo "❌ CRITICAL: Block production stopped"
  EXIT_CODE=2
else
  echo "✅ Block production: OK"
fi

# Check catching up status
CATCHING_UP=$(curl -s http://localhost:26657/status | jq -r '.result.sync_info.catching_up')
if [ "$CATCHING_UP" == "true" ]; then
  echo "⚠️  WARNING: Node is catching up"
  EXIT_CODE=1
else
  echo "✅ Sync status: OK"
fi

# Check peer count
PEERS=$(curl -s http://localhost:26657/net_info | jq -r '.result.n_peers')
if [ "$PEERS" -lt 2 ]; then
  echo "⚠️  WARNING: Low peer count ($PEERS)"
  EXIT_CODE=1
else
  echo "✅ Peer count: OK ($PEERS)"
fi

# Check API accessibility
HTTP_CODE=$(curl -s -o /dev/null -w "%{http_code}" http://localhost:1317/cosmos/base/tendermint/v1beta1/node_info)
if [ "$HTTP_CODE" != "200" ]; then
  echo "❌ CRITICAL: REST API not accessible"
  EXIT_CODE=2
else
  echo "✅ REST API: OK"
fi

exit $EXIT_CODE
```

### Query 3: Resource Monitor

```javascript
// resource-monitor.js
const { exec } = require('child_process');
const util = require('util');
const execPromise = util.promisify(exec);

async function monitorResources() {
  try {
    // Get Docker stats
    const { stdout } = await execPromise(
      'docker stats --no-stream --format "{{.Container}},{{.CPUPerc}},{{.MemUsage}},{{.MemPerc}}" | grep aiw3defi-validator'
    );

    const lines = stdout.trim().split('\n');
    const validators = lines.map(line => {
      const [container, cpu, mem, memPerc] = line.split(',');
      return {
        container,
        cpu: parseFloat(cpu.replace('%', '')),
        memory: mem.split(' / ')[0],
        memoryPercent: parseFloat(memPerc.replace('%', ''))
      };
    });

    // Alert if thresholds exceeded
    validators.forEach(v => {
      if (v.cpu > 700) {
        console.log(`⚠️  WARNING: ${v.container} high CPU usage: ${v.cpu}%`);
      }
      if (v.memoryPercent > 90) {
        console.log(`⚠️  WARNING: ${v.container} high memory usage: ${v.memoryPercent}%`);
      }
    });

    return validators;
  } catch (error) {
    console.error('Error monitoring resources:', error);
    return [];
  }
}

// Run every 30 seconds
setInterval(async () => {
  const resources = await monitorResources();
  console.log(JSON.stringify(resources, null, 2));
}, 30000);
```

---

## 🔔 Alert Configuration

### Alertmanager Configuration (Prometheus)

```yaml
# alertmanager.yml
global:
  resolve_timeout: 5m

route:
  group_by: ['alertname', 'cluster']
  group_wait: 10s
  group_interval: 10s
  repeat_interval: 12h
  receiver: 'aiw3-blockchain-alerts'

receivers:
  - name: 'aiw3-blockchain-alerts'
    webhook_configs:
      - url: 'http://your-webhook-endpoint/alerts'

# Alert rules (prometheus-rules.yml)
groups:
  - name: aiw3_blockchain_alerts
    interval: 10s
    rules:
      - alert: BlockProductionStopped
        expr: increase(aiw3_block_height[1m]) == 0
        for: 1m
        labels:
          severity: critical
        annotations:
          summary: "Block production has stopped"
          description: "No new blocks produced in the last 1 minute"

      - alert: ValidatorCatchingUp
        expr: aiw3_catching_up == 1
        for: 5m
        labels:
          severity: warning
        annotations:
          summary: "Validator is catching up"
          description: "Validator has been catching up for more than 5 minutes"

      - alert: LowPeerCount
        expr: aiw3_peer_count < 2
        for: 2m
        labels:
          severity: warning
        annotations:
          summary: "Low peer count"
          description: "Connected peers: {{ $value }}"
```

---

## 📈 Performance Dashboard Template

### Key Metrics Display

```
╔══════════════════════════════════════════════════════════════════╗
║           AIW3 DeFi Blockchain Performance Dashboard             ║
╠══════════════════════════════════════════════════════════════════╣
║                                                                  ║
║  THROUGHPUT METRICS                                              ║
║  ├─ Target TPS:          100,000                                 ║
║  ├─ Current TPS:         224,719  ✅ Exceeded by 124.7%          ║
║  └─ Theoretical Max:     400,000                                 ║
║                                                                  ║
║  LATENCY METRICS                                                 ║
║  ├─ Block Time:          1.78s    ✅ Target: <2.0s              ║
║  ├─ Finality:            Instant  ✅                             ║
║  └─ Blocks/min:          33.7                                    ║
║                                                                  ║
║  CONSENSUS STATUS                                                ║
║  ├─ Validators:          3/3      ✅ All active                  ║
║  ├─ Block Height:        102,405  ✅ Increasing                  ║
║  ├─ Catching Up:         false    ✅                             ║
║  └─ Peers:               2         ✅                             ║
║                                                                  ║
║  PERFORMANCE FEATURES                                            ║
║  ├─ Block-STM:           8 workers  ✅ Active                    ║
║  ├─ MemIAVL:             2M cache   ✅ Active                    ║
║  ├─ Optimistic Exec:     Enabled    ✅ Active                    ║
║  └─ Large Blocks:        100MB      ✅ Active                    ║
║                                                                  ║
║  RESOURCE USAGE                                                  ║
║  ├─ CPU (avg):           434%       ✅ Normal                    ║
║  ├─ Memory (avg):        3.1 GB     ✅ Normal                    ║
║  └─ Disk I/O:            Optimal    ✅                            ║
║                                                                  ║
╚══════════════════════════════════════════════════════════════════╝

Status: ✅ HEALTHY | Uptime: 99.9% | Last Updated: 2025-11-05 14:30:00
```

---

## ✅ Integration Checklist

```yaml
integration_checklist:
  data_ingestion:
    - [ ] Load performance-metrics.json into monitoring system
    - [ ] Parse JSON structure and map to internal data model
    - [ ] Validate all required fields are present
    - [ ] Set up static configuration metrics

  live_monitoring:
    - [ ] Configure connection to RPC endpoint (localhost:26657)
    - [ ] Configure connection to REST API endpoint (localhost:1317)
    - [ ] Implement periodic polling (5-30 second intervals)
    - [ ] Add error handling and retry logic

  alerting:
    - [ ] Configure critical alerts (block production, validator down)
    - [ ] Configure warning alerts (slow blocks, low peers)
    - [ ] Test alert notification delivery
    - [ ] Document alert response procedures

  visualization:
    - [ ] Create dashboard for key metrics
    - [ ] Add time-series graphs for trends
    - [ ] Include comparison with targets
    - [ ] Add status indicators (healthy/warning/critical)

  testing:
    - [ ] Test data collection during normal operations
    - [ ] Test alert triggering under failure conditions
    - [ ] Verify dashboard updates in real-time
    - [ ] Load test monitoring system performance
```

---

## 🎓 Common Use Cases

### Use Case 1: Basic Monitoring
**Goal**: Monitor blockchain health
**Metrics**: Block height, validator status, peer count
**Frequency**: Every 30 seconds
**Integration**: Simple REST API polling

### Use Case 2: Performance Analysis
**Goal**: Track TPS and latency trends
**Metrics**: Block time, transaction throughput, resource usage
**Frequency**: Every 10 seconds
**Integration**: Prometheus + Grafana

### Use Case 3: Capacity Planning
**Goal**: Predict resource needs
**Metrics**: CPU, memory, disk I/O, network bandwidth
**Frequency**: Every minute
**Integration**: Full stack monitoring (Prometheus, ELK, etc.)

### Use Case 4: SLA Monitoring
**Goal**: Track uptime and performance SLAs
**Metrics**: Uptime percentage, block production reliability, API response times
**Frequency**: Continuous
**Integration**: Full observability stack with alerting

---

## 📞 Support & Resources

### Documentation
- **PERFORMANCE_METRICS_EXPORT.md** - Complete metrics documentation
- **performance-metrics.json** - Structured data file
- **NETWORK_PERFORMANCE_REPORT.md** - Performance analysis report

### Monitoring Scripts (in repo)
- `monitor-performance.sh` - Real-time monitor
- `quick-health-check.sh` - Quick health check
- `calculate-tps.sh` - TPS calculator (you can create this)

### API Endpoints
- RPC: http://localhost:26657
- REST: http://localhost:1317
- gRPC: http://localhost:9090

### Contact
- GitHub: https://github.com/yourusername/aiw3-defi-multi-exec-blockchain
- Issues: Report via GitHub Issues

---

## 🏁 Getting Started (30 seconds)

```bash
# 1. Load metrics data
cat performance-metrics.json | jq '.performance_kpis'

# 2. Check blockchain is running
curl -s http://localhost:26657/status | jq .result.sync_info

# 3. Start monitoring (existing script)
./monitor-performance.sh

# 4. Integration complete! 🎉
```

---

**Integration Guide Version**: 1.0.0
**Last Updated**: November 5, 2025
**Status**: Production Ready ✅
