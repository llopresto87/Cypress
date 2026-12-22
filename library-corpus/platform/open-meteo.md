# open-meteo — platform

> Project-agnostic surface notes, kept in the seed's library corpus
> (`library-corpus/README.md`). This is a **hosted-platform surface**: the
> Open-Meteo forecast API has no package to install and no version number of
> its own beyond the `/v1/` path segment. Its documentation has no
> version-pinned URL, so this page is pinned by **retrieval date** instead: the
> surface below was confirmed against the upstream docs and terms pages on
> **2026-11-20**. Items marked observed in practice were seen in live calls
> against the documented surface, not stated by the docs. Which variables,
> units and base URL a project uses is the project's pin, recorded by
> `ingest-library` in its own wiki page. Re-confirm anything load-bearing
> against current upstream docs.

## What it is
**Open-Meteo** is a weather forecast HTTP JSON API.
`GET https://api.open-meteo.com/v1/forecast` takes a WGS84 coordinate and
returns the weather variables the caller selects, as current values, hourly
series or daily series. Upstream home: https://open-meteo.com/en/docs.

This page covers the `/v1/forecast` endpoint only. Open-Meteo's other
endpoints (historical archive, geocoding, air quality, marine, ensemble) are
not covered here.

## Install, setup and configuration
- **No API key for the free service.** The free service may be used only for
  non-commercial purposes: "Private or non-profit websites or apps that do not
  have subscriptions or advertising". The data is licensed CC-BY 4.0, so a
  product that shows it carries the attribution.
- **Commercial use** takes an `apikey` parameter ("Only required to commercial
  use") and a server host with the `customer-` prefix. Keep the base URL in
  configuration, beside the key, so moving from the free host to the
  commercial one is a configuration change and not a code change.
- Nothing to install: any HTTP client calls it.

## Core API / usage shape
- **Request parameters** (`GET /v1/forecast`):
  - `latitude`, `longitude`: required. Several locations are given
    comma-separated, and the response is then a list, one object per location.
  - `current`, `hourly`, `daily`: comma-separated variable lists, one per block
    of the response. `daily` requires `timezone`.
  - Units: `temperature_unit` (default `celsius`; `fahrenheit`),
    `wind_speed_unit` (default `kmh`; `ms`, `mph`, `kn`), `precipitation_unit`
    (default `mm`; `inch`).
  - `timeformat`: default `iso8601`; `unixtime`.
  - `timezone`: default `GMT`; `auto` resolves it from the coordinates.
  - Range: `past_days` (0-92, default 0), `forecast_days` (0-16, default 7),
    `forecast_hours`, `past_hours`, `forecast_minutely_15`,
    `past_minutely_15`, or an explicit `start_date` / `end_date`
    (`yyyy-mm-dd`).
  - `models`: default `auto`.
  - `cell_selection`: default `land`; `sea`, `nearest`.
  - `elevation`: `nan` disables statistical downscaling.
- **Soil and evapotranspiration** values are among the hourly variables:
  `soil_moisture_0_to_1cm` through `soil_moisture_27_to_81cm` (instant values,
  m³/m³) and `et0_fao_evapotranspiration` (sum over the preceding hour, mm; also
  a daily variable).
- **Response**:
  - `latitude` / `longitude` are the centre of the grid cell the model used,
    which "might be a few kilometres away from the requested coordinate";
  - `elevation`, `generationtime_ms`, `utc_offset_seconds`, `timezone`,
    `timezone_abbreviation`;
  - per requested block (`current`, `hourly`, `daily`): a value (current) or an
    array (hourly, daily) per variable, a `time` field, and a matching
    `*_units` map naming each variable's unit;
  - `current` is "based on 15-minutely weather model data" and carries
    `interval`, the number of seconds over which backward-looking sums and
    averages are computed (900 means the previous 15 minutes).
- **`weather_code`** is a WMO weather-interpretation code: 0-3 clear to
  overcast, 45 and 48 fog, 51-57 drizzle (freezing drizzle included), 61-67 rain
  (freezing rain included), 71-77 snow and snow grains, 80-86 rain and snow
  showers, 95-99 thunderstorm. 96 and 99 (thunderstorm with hail) come only from
  models with an explicit hail forecast.

## Idioms & best practices
- **A soft runtime dependency** (observed in practice). Call it through a
  dedicated HTTP client with explicit connect and read timeouts. On timeout,
  network error or invalid data, report unavailability. If the application
  supports an offline fixture, label it synthetic in the response and UI
  and exclude it from decisions that require real weather data.
- **Bind only the fields you use and ignore unknown ones**, so an added
  response field does not break the reader.
- **Request the units you display** with the unit parameters, and read each
  variable's unit from the `*_units` map rather than assuming it.
- **Pass `timezone`** (or `auto`) whenever the caller reads local times or asks
  for `daily`; with the default `GMT`, every time comes back in GMT.

## General pitfalls
- **The returned coordinate identifies the selected grid cell's centre.**
  It can differ from the request by several kilometres. The API promises
  no maximum displacement. Match locations by the requested coordinate.
- **WMO codes are not another provider's condition codes.** The code spaces
  differ, so a mapping table written for another weather API mislabels every
  reading. Map from the WMO table above.
- **Hail codes depend on the model.** 96 and 99 never appear from a model
  without a hail forecast, so a condition keyed on hail tested against one
  model may never fire against another.
- **Errors are HTTP 400 with a JSON body** `{"error": true, "reason": "<text>"}`.
  Read `reason` into the log; a client that only checks the status loses the
  cause.

## Testing
- No testing patterns are recorded for this surface.

## Security defaults
- The free tier holds no secret, and the host is HTTPS.
- The commercial `apikey` travels as a URL query parameter, so it follows from
  its placement that it lands in access logs and in any proxy that records
  URLs; redact the parameter before a URL is logged.

## Operational behaviour
- **Free-service limits** (terms at the retrieval date): "less than 10'000 API
  calls per day, 5'000 per hour and 600 per minute". A caller polling on a
  schedule sizes its interval against the per-day figure across every location
  it polls.
- **Failure handling** follows the soft-dependency idiom above (observed in
  practice): explicit timeouts on both connect and read, and a fallback on any
  failure, so a slow or unreachable API never holds the caller's request.

## Interop
- None recorded.

## Major lines
- Versioned in the path (`/v1/`); no differences between lines are recorded.

## Upstream docs
- Forecast API docs (parameters, response, WMO codes, errors): https://open-meteo.com/en/docs
- Terms (free-use conditions, limits, licence): https://open-meteo.com/en/terms
