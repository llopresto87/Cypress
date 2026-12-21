# spring-boot — maven

> Project-agnostic surface notes, kept in the seed's library corpus
> (`library-corpus/README.md`). Orientation for a library, not a record of one
> project's versions: for exact pins, CVEs, and per-release behavior, run
> `ingest-library` against the project's own lockfile.

## What it is
An opinionated JVM application framework that stands up production-ready Spring
applications with minimal configuration. It provides auto-configuration (beans
are wired based on what is on the classpath), a curated starter-dependency BOM,
an embedded servlet container so an app runs as a self-contained executable jar,
and Actuator for production operations. Canonical coordinates:
`org.springframework.boot:spring-boot-starter-parent` as the parent POM (or the
`spring-boot-dependencies` BOM imported in `dependencyManagement`), plus
`spring-boot-starter-*` modules (e.g. `spring-boot-starter-web`,
`spring-boot-starter-actuator`) for each capability. Two development-time
modules are covered here too: `org.springframework.boot:spring-boot-devtools`
(restart and live reload while developing) and
`org.springframework.boot:spring-boot-properties-migrator` (reports renamed and
removed configuration keys during an upgrade). It sits on
[`spring-framework`](./spring-framework.md), whose version its BOM supplies.

Support policy (open-source): a major line is supported for up to three years
and each minor release for at least twelve months, and you must be on a
supported minor to get fixes, so stopping on an old minor ages out of support
however young the major is. Commercial support runs longer, and only the last
minor of each major gets the extended enterprise period. Exact end dates live on
https://spring.io/projects/spring-boot#support, not here.

## Install, setup and configuration
- **Parent or BOM.** The starter parent gives managed versions, plugin
  management, `maven.compiler.release` from `<java.version>`, and the
  `-parameters` compiler flag. An imported `spring-boot-dependencies` BOM gives
  versions only; overriding a managed version then needs a
  `<dependencyManagement>` entry before the import, because version properties
  work only through the parent (the mechanism is on [`maven`](../cli/maven.md)).
- **Starters carry no `<version>`.** A version on a Boot starter means something
  is working around the parent; find out why before copying it (observed in
  practice).
- **Externalized configuration** is layered and later sources override earlier
  ones: packaged `application.properties` / `application.yml`, then
  profile-specific files, environment variables, Java system properties and
  command-line arguments, among others (the reference lists the full order).
  `SPRING_APPLICATION_JSON` supplies inline JSON through an environment
  variable or system property. Relaxed binding maps an environment variable such
  as `MANAGEMENT_TRACING_ENABLED` onto `management.tracing.enabled` (dots to
  underscores, dashes removed, uppercase, a list index as `_0_`); refer to
  properties in their canonical kebab-case form. That mapping "is applied to the
  `systemEnvironment` property source and to any additional property source
  whose name ends with `-systemEnvironment`" (and that is a
  `SystemEnvironmentPropertySource`): a source with any other name that holds
  environment-style keys is read as dotted names only, so `SPRING_X_YZ` there
  never binds `spring.x.yz`. When checking a bound value, read it back through
  `Environment.getProperty` (the binder's view), not from the source.
  `SpringApplication.setEnvironmentPrefix` adds a prefix to system-environment
  lookups only. Observed in practice (bytecode read): the `env:` config-data
  import reads the process environment directly (`System.getenv`), not the
  `systemEnvironment` property source.
- **Imports.** `spring.config.import` pulls in further sources; `optional:`
  lets the application start when a location is missing, and `configtree:`
  reads a directory of mounted files as properties. The legacy `bootstrap.yml`
  belongs to Spring Cloud; see [`spring-cloud`](./spring-cloud.md). Before
  extending config data with a resolver or loader of your own: exactly one
  loader may claim a resource, and when two accept it `ConfigDataLoaders` throws
  `IllegalStateException("Multiple loaders found for resource …")`, so ordering
  never picks one; give a custom resolver its own `ConfigDataResource` subtype
  so its loader is the only match. Observed in practice (bytecode read):
  resolvers come from `spring.factories`, sorted with the standard resolver
  moved last, and the first whose `isResolvable` is true wins; a `;`-separated
  group reaches the resolvers whole; each comma item of `spring.config.import`
  is trimmed of characters up to U+0020; a resource loads once ("Already loaded
  resource … ignoring location …"); and the importer catches only not-found and
  `IOException`. A config tree keeps file names as written (no lower-casing),
  trims trailing newlines and hides only path elements that start with `..`, so
  a mounted file named `.spring.profiles.include` or `spring.config.import`
  becomes a property like any other.
- **Profiles.** `spring.profiles.active`, `spring.profiles.default` and
  `spring.profiles.include` may appear only in non-profile-specific documents,
  never in an `application-<profile>.yml` or a document activated by
  `spring.config.activate.on-profile`.
- **Typed configuration.** `@ConfigurationProperties` gives type safety,
  `@Validated` validation, relaxed binding and IDE metadata. Records bind
  through their constructor with no extra annotation (unless the record has
  several constructors), and `@ConfigurationPropertiesScan` registers the
  classes in bulk. Constructor binding needs classes compiled with
  `-parameters`; the starter parent and Boot's Gradle plugin set it, a build that
  imports the BOM must set it itself.
- **Datasource.** Set `spring.datasource.url`; without it Boot auto-configures
  an embedded database (H2, HSQL, or the deprecated Derby) whenever one is on
  the class path, with no URL needed. So a profile that misses its URL does not
  fail at start-up when an embedded driver sits on the runtime class path beside
  the production one: it comes up healthy on an empty in-memory database.
  `spring.datasource.embedded-database-connection=none` turns the embedded
  fallback off, and keeping the embedded driver in `test` scope keeps it out of
  the packaged application.
- **Database initialization.** `spring.sql.init.mode` decides whether
  `schema.sql` and `data.sql` run: by default only for an embedded in-memory
  database (H2, HSQLDB, Derby), never for MySQL or Postgres unless set to
  `always` (`never` disables it). So a seed script that creates the first
  account never reaches a production database, and with self-registration off
  nobody can log in. Before switching to `always`, which runs the scripts on
  every start, make them idempotent (no fixed ids that collide on the second
  run), or seed the first account through the migration tool. Script
  initialization runs before JPA schema creation; set
  `spring.jpa.defer-datasource-initialization=true` for scripts that build on
  Hibernate's DDL. See [`h2`](./h2.md).
- **Logging.** The starters use Logback and route JUL, Commons Logging, the
  Log4j API and SLF4J into it, but each facade still picks its provider on its
  own: JBoss Logging reads the system property `org.jboss.logging.provider`
  (`jboss`, `jdk`, `log4j2`, `slf4j`) once into a static final, the Log4j API
  by provider discovery, Commons Logging per class loader. Observed in practice:
  a provider property set before Boot starts (command line,
  `JAVA_TOOL_OPTIONS`) routes that facade around Logback and around every level
  set there. The logging system itself is chosen only by system property
  (`org.springframework.boot.logging.LoggingSystem=<fqcn>`, or `none` to turn
  Boot's logging configuration off): "The only way to change the logging system
  or disable it entirely is through System properties". Boot copies logging
  properties into system properties the Logback configuration reads
  (`logging.pattern.console` to `CONSOLE_LOG_PATTERN`, `logging.file.path` to
  `LOG_PATH`, `logging.file.name` to `LOG_FILE`, and more); in Logback write
  the default with `:`, not `:-`. `logback.xml` loads too early for Boot's
  extensions, so use `logback-spring.xml` or `logging.config`; the extensions
  do not work with Logback's `scan`. Predefined logger groups: `web`
  (`org.springframework.core.codec`, `org.springframework.http`,
  `org.springframework.web`, `org.springframework.boot.actuate.endpoint.web`,
  `org.springframework.boot.web.servlet.ServletContextInitializerBeans`) and
  `sql` (`org.springframework.jdbc.core`, `org.hibernate.SQL`, jOOQ's
  `LoggerListener`); `logging.group.<name>` defines more. Because the
  `debug`/`trace` switches (Core API below) and groups also set levels, a check
  that reads only `logging.level.<logger>` misses them: decide a logger's
  effective level on the live logger context after Boot applied them.

## Core API / usage shape
- An application class annotated `@SpringBootApplication` (which composes
  `@Configuration`, `@EnableAutoConfiguration`, and `@ComponentScan`) launched
  via `SpringApplication.run(...)`.
- Starters are dependency aggregates: adding one starter pulls the whole,
  version-aligned set of libraries for a capability rather than listing each
  transitively.
- Auto-configuration classes back off when the developer supplies their own bean
  (conditional configuration), so defaults are overridable by declaring a
  competing bean. Exclusions are a union: `AutoConfigurationImportSelector`
  puts the annotation's `exclude` and `excludeName` and the
  `spring.autoconfigure.exclude` property into one set, so a property can add
  exclusions but never undo one written on the annotation.
- **The auto-configuration report** says what was applied and why: start with
  `--debug` (or `debug=true`) to log the conditions report, or read the
  `conditions` Actuator endpoint. The switch is not DEBUG everywhere: it raises
  "a selection of core loggers (embedded container, Hibernate, and Spring
  Boot)"; `trace=true` raises the embedded container, Hibernate schema
  generation "and the whole Spring portfolio". The reference does not say how
  the switch and an explicit `logging.level` interact (observed in practice:
  the explicit level wins).
- Externalized configuration is layered (property/YAML files, environment
  variables, command-line args, profiles) and bound into typed configuration
  objects.
- **Actuator endpoints** include `health`, `info`, `conditions`, `beans`,
  `configprops`, `env`, `mappings`, `loggers`, `metrics`, `heapdump` and
  others; `livenessstate` and `readinessstate` health indicators back the
  liveness and readiness probe groups.

## Idioms & best practices
- Import the starter-parent or the BOM once so transitive dependency versions
  are aligned across an entire fleet of services (BOM-driven version alignment);
  avoid pinning individual Spring/third-party versions that the BOM already
  governs.
- Prefer a starter over hand-assembling its constituent dependencies; let
  auto-configuration wire the defaults and override only the specific beans you
  need to change.
- Use Actuator as the standard mechanism for exposing health, readiness, and
  metrics endpoints; it integrates with Micrometer to publish to external
  metrics/monitoring registries.
- Use profiles and externalized configuration for per-environment differences
  rather than branching in code.
- Prefer `@ConfigurationProperties` over scattered `@Value` (it also evaluates
  no SpEL; see Security defaults), and constructor
  injection (`final` fields, one constructor, no `@Autowired`) over field
  injection.
- A version-property override on the parent (`<tomcat.version>` and the like)
  patches one managed library without moving the Boot line. Observed in
  practice: it silently regresses or overshoots when a later parent bump keeps
  it unexamined, so review every override at each parent bump.
- During an upgrade add `spring-boot-properties-migrator` (runtime scope): at
  start-up it reports renamed or removed keys and temporarily remaps them.
  Remove it once the migration is done.
- Keep secrets out of environment variables where you can: the reference says
  they "have drawbacks" for secrets and offers mounted configuration trees
  (`configtree:`) instead. Boot has no built-in property encryption.
- Run each service on its own parent and let the parent decide runtime
  versions: a library jar compiled against an older Boot runs on the
  *consuming* application's BOM classpath (observed in practice; it follows
  from Maven mediation).

## General pitfalls
- Auto-configuration is classpath-driven: adding or removing a dependency can
  silently change which beans get configured. When behavior appears "magic,"
  inspect the auto-configuration report rather than guessing.
- Actuator endpoints can expose sensitive operational detail; deliberately
  choose which endpoints are exposed and how they are secured rather than
  exposing everything.
- Overriding one auto-configured bean can disable a chain of related
  auto-configuration that depended on the default; verify the surrounding wiring
  still holds after a manual override.
- **Unknown property keys bind nothing and fail nothing** (observed in
  practice). A renamed key stays "configured", the service starts healthy, and
  it falls back to defaults, such as `localhost` for a datastore. A key whose
  deprecation level is `error` in `spring-configuration-metadata.json` binds
  nothing either. Audit renamed keys at every upgrade. The costliest case is a
  raised limit: `server.max-http-header-size` stopped binding within the Boot 3
  line (see Major lines), so a service that raised it is back on the 8KB
  default of `server.max-http-request-header-size`, and only requests with
  large headers (a big bearer token, many cookies) fail, rarely and in front
  of users. A dead key can also read like a live switch:
  `management.security.enabled` (and the rest of `management.security.*`) was
  removed in Boot 2.0, when the Actuator lost its separate security
  auto-configuration (the 2.0 migration guide), so on 2 and later it binds nothing
  while looking as if it turned actuator authentication off. Remove it at the
  upgrade; actuator security comes from the application's Spring Security
  chain.
- **`@PropertySource` on a YAML file reads it as properties** (observed in
  practice). A configuration class that named `classpath:/application.yml` in
  `@PropertySource` loaded the YAML through the properties parser, where a line
  such as `some.flag: true` is a valid key/value pair, so a base-file
  value leaked past the profile file that set it otherwise. Do not point
  `@PropertySource` at YAML. Where a security switch must hold, pin it from the
  environment, which outranks every file-based source, and prove it with a
  request that a protected endpoint answers with 401 or 403, not 200.
- **A profile with no backing document** (observed in practice). An active
  profile name that matches no `application-<profile>.yml` contributes nothing
  and reports nothing.
- **Exposure widening.** Over HTTP only `health` is exposed by default.
  Widening `management.endpoints.web.exposure.include` (worst case `'*'`)
  together with a security allow-list entry like `/actuator/**` publishes every
  enabled endpoint unauthenticated, and a later-added endpoint is published
  with no further step.
- **A custom `SecurityFilterChain` turns off Boot's actuator security.** With
  Spring Security present and no chain of your own, Boot secures every actuator
  except `/health`; once you define a chain, Boot backs off, and an app-wide
  `permitAll` then opens every exposed endpoint. A configuration flag that
  flips the whole chain to `permitAll` is covered on
  [`spring-security`](./spring-security.md).
- **A separate management port** (`management.server.port`) keeps Actuator off
  the application port, which the reference recommends for security. Boot runs
  that port as a child context and, when Spring Security is present, reuses the
  application's security filter chain there (Boot's source; the reference is
  silent), so the application's request matchers also decide what the
  management port answers. Liveness and scrape endpoints need their own narrow
  permit entries (`health`, `health/**`, `info`, `prometheus`, never
  `/actuator/**`), and a health-check carve-out removed on the theory that the
  chain does not reach that port turns every container health check into 401.
  Keep sensitive endpoints closed twice: left out of the exposure list (404)
  and not permitted (401). Probe the real port before changing either. The
  reference also warns that a separate port can make health checks unreliable.
  Observed in practice (bytecode read): the child context takes its
  configurations from `ManagementContextConfiguration.imports`;
  `@ManagementContextConfiguration` classes are `@Configuration` too, so
  component scan also picks them up when they sit under a scanned package; and
  the child receives only the lazy-init post-processor from the parent, since
  post-processors are per container (see
  [`spring-framework`](./spring-framework.md)).
- **An optional dependency can take the aggregate health down.** When mail is
  configured, its health indicator connects to the SMTP server, so a dead relay
  or credential turns `/actuator/health` DOWN and fails every container health
  check that reads it; `spring.mail.test-connection=true` makes the same
  failure stop start-up. Decide which dependencies the probe a platform reads
  should include: turn the mail indicator off
  (`management.health.mail.enabled=false`, the per-indicator switch) or move
  the probe to a health group that leaves it out, and record that the
  exclusion is deliberate.
- **Java Util Logging under an executable jar or a servlet container.** The
  reference warns of "known classloading issues with Java Util Logging ... when
  running from an 'executable jar'" (avoid JUL there), and in a servlet
  container JUL output "is not routed into your application's logs".
- **`spring.datasource.hikari.log-writer` creates a file during binding**
  (observed in practice; neither the Boot nor the HikariCP docs say so). Bound
  from a String, Boot converts it with `new PrintWriter(String)`, which creates
  or truncates that file while binding, and `HikariDataSource.setLogWriter` is
  a no-op before the pool exists.
- **Fat-jar resources.** Read class-path resources as streams; a jar entry is
  not a file (see [`spring-framework`](./spring-framework.md)).
- **DevTools** belongs in `optional` scope (Maven) or `developmentOnly`
  (Gradle). Boot's repackaging excludes it by default (`excludeDevtools`), and
  it turns itself off when the application runs fully packaged; packaging that
  bypasses Boot's plugin does not get the exclusion.
- **Multi-repository fleets** (observed in practice). With no shared parent,
  nothing makes two services on "the same" Boot line resolve the same versions;
  diff `dependency:tree` across them.
- **The declared parent is not the deployed version** (observed in practice).
  To answer "is fix X live", list the jars under `BOOT-INF/lib` of the running
  artifact, where `JarLauncher` loads them from.
- **Coordinate moves** drop a dependency out of BOM management; the MySQL driver
  moved to `com.mysql:mysql-connector-j` (see
  [`mysql-connector-j`](./mysql-connector-j.md)).

## Testing
- `@SpringBootTest` loads the full context. By default it starts no server
  (`webEnvironment = MOCK`); `RANDOM_PORT` and `DEFINED_PORT` start a real one.
- Test slices (`@WebMvcTest`, `@DataJpaTest` and the others) load only the beans
  one layer needs. A nested `@TestConfiguration` adds to the primary
  configuration instead of replacing it.
- `@MockitoBean` and `@MockitoSpyBean` (from Spring Framework) define mocks and
  spies in the context; Boot's own `@MockBean` and `@SpyBean` are gone on Boot 4.
- Testcontainers: `@ServiceConnection` on a container field wires the matching
  connection properties; `@DynamicPropertySource` is the more verbose,
  more flexible alternative. See [`testcontainers`](./testcontainers.md).
- Under `@SpringBootTest`, metrics registries other than the in-memory one are
  not auto-configured; add `@AutoConfigureMetrics` when a test needs them. The
  same holds for reporting tracing components; the annotation for each Boot line
  is on [`micrometer-tracing`](./micrometer-tracing.md).
- Wire a properties-migrator run and a renamed-key audit into upgrade work; a
  green test suite says nothing about keys that silently stopped binding. For a
  value that matters at run time, such as a raised header limit, assert the
  bound value in a context test (inject `ServerProperties` or read the key from
  the `Environment`), and probe the running service with a request just under
  the intended limit. Observed in practice: across a Boot major upgrade a
  header-size key left under its old name silently drops a raised limit back
  to the default, and neither the test suite nor a health check notices.

## Security defaults
- On Boot 3 and later only the `health` endpoint is exposed by default, over
  HTTP and over JMX. On Boot 2 the JMX default was
  `management.endpoints.jmx.exposure.include=*`, so, wherever JMX was on
  (`spring.jmx.enabled`, off by default from 2.2), every enabled endpoint was
  reachable over it while HTTP exposed `health`.
- **Actuator access is opt-out; make it opt-in.** From Boot 3.4,
  `management.endpoints.access.default=none` plus
  `management.endpoint.<id>.access=read-only` (or `unrestricted`) per endpoint
  turns access opt-in, and `management.endpoints.access.max-permitted` caps
  every endpoint and "takes precedence over the default access or an individual
  endpoint's access level". For exposure, "the `exclude` property takes
  precedence over the `include` property". Access (may the operation run) and
  exposure (is it published over HTTP or JMX) are separate controls: set both,
  and secure the endpoints with a chain matched by endpoint, not by path (see
  [`spring-security`](./spring-security.md)).
- `management.endpoint.health.show-details` (and `show-components`) default to
  `never`; `when-authorized` needs an authorizing security chain on the port
  that serves Actuator, or it has nothing to authorize against.
- `env`, `configprops` and `quartz` values are always masked by default on
  Boot 3 and later (`show-values`: `never`, `when-authorized`, `always`). On
  Boot 2 only keys that looked sensitive (password, secret, key, token,
  credentials) were masked. Do not rely on masking: keep `env`, `configprops`
  and `heapdump` unexposed.
- With Spring Security on the class path and no chain of your own, every
  actuator except `/health` is secured.
- No built-in property encryption.
- **Configuration that loads or runs code.** Some keys a deployment can set
  load a class or run code; where whoever supplies configuration is not fully
  trusted with code, treat them as code.
  - `spring.main.sources` takes "class names, package names, or XML resource
    locations to include in the ApplicationContext". `SpringApplication` loads
    them with its bean-definition loader, outside the auto-configuration import
    selector, so an auto-configuration excluded by annotation or property but
    named there is registered anyway. Observed in practice (bytecode read):
    `server.servlet.jsp.*` registers a named servlet class in both embedded
    servers.
  - `logging.structured.format.console` / `.file` take the fully qualified name
    of a `StructuredLogFormatter`, constructed with injected parameters.
  - Under `spring.datasource.hikari.*`, the `*-class-name` settings
    (`exception-override-class-name`, `driver-class-name`, and from HikariCP's
    7 line `credentials-provider-class-name`) load and construct the named
    class inside the setter, during binding and before the pool exists, so a
    guard must refuse these names at binding time, not inspect the built pool.
    `connection-init-sql` runs on every new connection before it enters the
    pool and `connection-test-query` on validation (HikariCP "strongly
    recommend[s] not setting" the latter on JDBC4 drivers): review both like a
    migration. A String value for `metric-registry` or `health-check-registry`
    is a JNDI name passed to `InitialContext.lookup` (the README calls both
    programmatic-only and is silent on the lookup), so refuse a String there.
    The system property `hikaricp.configurationFile` makes the no-argument
    `HikariConfig` / `HikariDataSource` constructor load that properties file
    (the constructor Javadoc says `hikari.configurationFile`; the code reads
    `hikaricp.configurationFile`). On HikariCP's 7 line
    `setCredentialsProviderClassName` writes the name into the exception-override
    field (binary and upstream source agree; CHANGES lists no fix), so
    `getCredentialsProviderClassName()` stays null: decide on
    `getCredentialsProvider()` / `getExceptionOverride()`, never on the
    class-name getters.
  - Refuse such keys, or decide which settings an operator may supply by the
    property source they come from (an allowlist by origin). Observed in
    practice, enumerating refused names does not converge: each review found
    one more.
- **SpEL in property values reaches `@Value`.** The reference: "SpEL
  expressions from application property files are not processed at time of
  parsing these files … If the value of a property from an application property
  file is a SpEL expression, it will be evaluated when consumed through
  `@Value`." `@ConfigurationProperties` evaluates no SpEL. A value an operator
  can set (environment variable, config tree, config server) that reaches a
  `@Value` is therefore code; the mechanism, and the missing switch to turn it
  off, are on [`spring-framework`](./spring-framework.md).
- **Forwarded headers.** `server.forward-headers-strategy` defaults to `NONE`,
  or to `NATIVE` when Boot detects a supported cloud platform. `NATIVE` hands
  the `X-Forwarded-*` headers to the web server; `FRAMEWORK` uses Spring's
  `ForwardedHeaderFilter` instead. On Tomcat, `NATIVE` installs the remote-IP
  valve, which honours forwarded headers only when the immediate peer matches
  `server.tomcat.remoteip.internal-proxies`. Its default covers the private,
  link-local, carrier-grade NAT and loopback ranges, so a reverse proxy on a
  private network is trusted, and every forwarded header it passes through
  (client IP, protocol, host, port) reaches the application and the redirects
  it builds. The Spring reference puts the duty on the edge: a proxy at the
  edge of trust must remove both the standard `Forwarded` and the
  `X-Forwarded-*` headers from incoming requests. Have the edge overwrite or
  strip every forwarded header the application reads, and prove it with a
  request carrying a spoofed `X-Forwarded-Host` that must not show up in a
  redirect `Location`. An empty `internal-proxies` trusts every peer, which the
  reference says not to do in production.

## Operational behaviour
- **Graceful shutdown** is on by default on current lines for Jetty, Reactor
  Netty and Tomcat: in-flight requests may finish, no new ones are accepted.
  Bound the wait with `spring.lifecycle.timeout-per-shutdown-phase`. Earlier
  lines needed `server.shutdown=graceful`. Shutdown from an IDE may be immediate.
- **Web-server lifecycle phase.** The embedded web server starts and stops in
  the `SmartLifecycle` phase `WebServerApplicationContext.START_STOP_LIFECYCLE_PHASE`,
  and graceful shutdown runs in `GRACEFUL_SHUTDOWN_PHASE` (a constant since
  4.0). A `SmartLifecycle` at `START_STOP_LIFECYCLE_PHASE - 1` starts before
  the port opens; the refresh order around it is on
  [`spring-framework`](./spring-framework.md).
- **Environment post-processor order.** Every `EnvironmentPostProcessor` runs
  from `EnvironmentPostProcessorApplicationListener`, ordered by
  `Ordered.HIGHEST_PRECEDENCE + n`: `SPRING_APPLICATION_JSON` at +5, the
  system-environment processor one before it (+4), config data at +10
  (observed in practice: random values at +1, Cloud Foundry at +5). A custom
  processor that must decide before config data loads (which sources to trust,
  say) orders itself below +10; observed in practice, config data resolves
  placeholders against config-tree sources during its own stage.
- **Executable jars and containers.** `JarLauncher` loads nested jars from
  `BOOT-INF/lib/`. Running from an exploded directory is faster and recommended
  in production: `java -Djarmode=tools -jar app.jar extract` unpacks it, and the
  layered layout separates dependencies from application classes so an image
  rebuild reuses the dependency layers. Within the Boot 3 line the launcher
  classes moved to `org.springframework.boot.loader.launch`; scripts that name
  the old class must follow.
- **A second `main` class in one executable jar.** Two classes with a `main`
  make the build plugin's main-class detection ambiguous; pin the application
  with the plugin's main-class setting, which the jar records as `Start-Class`
  (the manifest's `Main-Class` is the launcher, and the launcher "ultimately
  calls your `main()`" from `Start-Class`). Start the other class from the same
  jar through `PropertiesLauncher`, whose `loader.main` property ("Name of main
  class to launch"; also `LOADER_MAIN` or a manifest entry) overrides it:
  `java -cp app.jar -Dloader.main=<other.Main>
  org.springframework.boot.loader.launch.PropertiesLauncher args...`
  (launcher package of the Boot 3 line on). It reads `BOOT-INF/lib/` by
  default, so the nested jars are on the class path without `Class-Path`
  entries. The `-cp` form is confirmed in practice on a real run; the
  specification page shows `-Dloader.main` with `-jar` and does not show `-cp`.
- Liveness and readiness health groups are on by default and can be served on
  the main or the management port.

## Interop
- [`spring-framework`](./spring-framework.md): Boot 3 runs Framework 6, Boot 4
  runs Framework 7.
- [`spring-cloud`](./spring-cloud.md): each Boot line pairs with a Cloud release
  train; keep the two matched.
- [`spring-security`](./spring-security.md): Boot's security auto-configuration
  and the actuator rules above.
- [`jackson`](./jackson.md): the default JSON engine and its customization.
- [`micrometer-tracing`](./micrometer-tracing.md) and
  [`sleuth-zipkin`](./sleuth-zipkin.md): tracing on Boot 3 and later, and before.
- [`maven`](../cli/maven.md) and [`java`](../language/java.md): build and
  language-level coupling.

## Major lines
### Boot 2
`javax.*`. Late in the 2 line, circular bean references became forbidden by
default (`spring.main.allow-circular-references` is the escape hatch; break the
cycle instead), and the default MVC path matcher changed from `AntPathMatcher`
to `PathPatternParser` (springfox breaks;
`spring.mvc.pathmatch.matching-strategy=ant-path-matcher` reverts it; Spring
Security `mvcMatchers` need a leading slash). The last 2 line introduced
`META-INF/spring/org.springframework.boot.autoconfigure.AutoConfiguration.imports`
for registering auto-configuration. With JMX on, every enabled Actuator
endpoint is exposed over it by default (see Security defaults).

### Boot 2 to Boot 3
Upgrade to the latest release of the last 2 line first. Then: Java 17 minimum;
`javax.*` becomes `jakarta.*` (a transitive `javax.servlet-api` can sneak back
in, so check `dependency:tree`, observed in practice); registration of
auto-configuration in `spring.factories` replaced by the `.imports` file;
trailing-slash matching off; Spring Security 6; Hibernate 6 (dialect and
id-generation changes, observed in practice); Actuator `env` / `configprops`
values masked by default; Spring Cloud Sleuth replaced by Micrometer Tracing.
`server.max-http-header-size` is deprecated in 3.0 in favour of
`server.max-http-request-header-size`, and both now limit only the request
headers (on Tomcat the old key had limited response headers too; a
`WebServerFactoryCustomizer` sets a response limit on Tomcat or Jetty). In 3.0
and 3.1 the old key still forwards to the new one; from 3.2 it is gone from
`ServerProperties` and its metadata deprecation level is `error`, so it binds
nothing (the pitfall above). Rename it when moving to Boot 3, not when it
stops working.

### Boot 3 to Boot 4
Spring Framework 7 and still Java 17 or later. Auto-configuration is split into
per-technology modules, and packages move with it: each module's root package
is `org.springframework.boot.<module>` (for example `@EntityScan` moves to
`org.springframework.boot.persistence.autoconfigure.EntityScan`); "classic"
starters bring all modules for a quick upgrade and should be left later.
**Jackson 3 is the default JSON library**; the deprecated route that keeps
Jackson 2 is on [`jackson`](./jackson.md). On that route
`Jackson2ObjectMapperBuilderCustomizer` lives in
`org.springframework.boot.jackson2.autoconfigure` (moved from
`org.springframework.boot.autoconfigure.jackson`) and is deprecated for removal
since 4.0, so repoint its imports; the Jackson 3 counterpart is
`JsonMapperBuilderCustomizer`. Tracing needs a dedicated starter
(`spring-boot-starter-zipkin` or `spring-boot-starter-opentelemetry`).
`spring-boot-starter-aop` is renamed `spring-boot-starter-aspectj`.
`@MockBean` and `@SpyBean` are removed in favour of `@MockitoBean` and
`@MockitoSpyBean`. Undertow support is dropped (no Servlet 6.1). Optional
Maven dependencies are no longer packed into the executable jar
(`<includeOptional>true</includeOptional>` restores that). DevTools live reload
is off by default.

## Upstream docs
- https://spring.io/projects/spring-boot
- https://docs.spring.io/spring-boot/
- https://docs.spring.io/spring-boot/reference/features/external-config.html
- https://docs.spring.io/spring-boot/reference/actuator/endpoints.html
- https://docs.spring.io/spring-boot/reference/features/logging.html
- https://docs.spring.io/spring-boot/reference/testing/spring-boot-applications.html
- https://docs.spring.io/spring-boot/reference/data/sql.html (embedded database support)
- https://docs.spring.io/spring-boot/how-to/webserver.html (running behind a front-end proxy)
- https://docs.spring.io/spring-boot/appendix/application-properties/index.html
- https://docs.spring.io/spring-boot/<major.minor>/appendix/dependency-versions/coordinates.html
  (managed versions of one line). The unversioned
  `https://docs.spring.io/spring-boot/appendix/dependency-versions/coordinates.html`
  serves the current release; read
  managed versions from the line-pinned URL. Observed in practice: an ingest
  for one Boot line silently recorded another line's managed versions from the
  unversioned page.
- https://docs.spring.io/spring-boot/specification/executable-jar/launching.html and https://docs.spring.io/spring-boot/specification/executable-jar/property-launcher.html (launchers, `Start-Class`, `loader.main`)
- https://github.com/spring-projects/spring-boot/wiki/Spring-Boot-3.0-Migration-Guide
- https://github.com/spring-projects/spring-boot/wiki (migration guides per major)
- https://spring.io/support-policy
- https://mvnrepository.com/artifact/org.springframework.boot
