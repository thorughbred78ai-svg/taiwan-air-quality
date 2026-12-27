#!/bin/sh
# taiwan-air-quality API examples (service on 127.0.0.1:8928)
set -eu
curl -s http://127.0.0.1:8928/healthz; echo
curl -s http://127.0.0.1:8928/api/aqi | head -c 600; echo
curl -s http://127.0.0.1:8928/api/counties | head -c 600; echo
curl -s http://127.0.0.1:8928/api/grades | head -c 400; echo
curl -s http://127.0.0.1:8928/api/uv; echo
curl -s http://127.0.0.1:8928/api/timeseries | head -c 600; echo
curl -s "http://127.0.0.1:8928/api/timeseries?series=national_avg_aqi"; echo
curl -s "http://127.0.0.1:8928/api/timeseries.csv?series=national_avg_aqi" | head -5
curl -s http://127.0.0.1:8928/api/indicators | head -c 600; echo
curl -s "http://127.0.0.1:8928/api/export.csv" | head -5
