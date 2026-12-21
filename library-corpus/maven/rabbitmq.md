# rabbitmq — maven

> Project-agnostic surface notes, kept in the seed's library corpus
> (`library-corpus/README.md`). Orientation for a library, not a record of one
> project's versions: for exact pins, CVEs, and per-release behavior, run
> `ingest-library` against the project's own lockfile.

## What it is
RabbitMQ is an AMQP message broker for asynchronous, decoupled messaging
between services. Producers publish to an exchange, which routes messages to
queues according to bindings, and consumers subscribe to the queues. JVM
services connect through the Java client `com.rabbitmq:amqp-client` (and
`com.rabbitmq:stream-client` for streams), usually through Spring AMQP,
`org.springframework.amqp:spring-rabbit` on top of
`org.springframework.amqp:spring-amqp`, added with the Boot starter
`org.springframework.boot:spring-boot-starter-amqp`. Boot manages all of these
versions. Spring AMQP gives a template for sending and receiving and
message-driven POJOs (`@RabbitListener`); Spring Cloud Stream is a further
layer ([`spring-cloud-stream.md`](./spring-cloud-stream.md)). Upstream homes:
https://www.rabbitmq.com/docs (broker), https://docs.spring.io/spring-amqp/reference/
(Spring AMQP), https://docs.spring.io/spring-boot/reference/messaging/amqp.html
(Boot). The broker's release-information page lists each series with its
community and commercial support windows; community support is short (months),
so read the page rather than assuming.

## Install, setup and configuration
- **Boot connection** (`spring.rabbitmq.*`): `host` `localhost`, `port` 5672
  (5671 with SSL), `username` and `password` `guest`, `virtual-host`;
  `addresses` overrides host and port, and an `amqps://` address turns SSL on.
- Boot auto-configures `AmqpTemplate`, `AmqpAdmin` (`spring.rabbitmq.dynamic`,
  default true) and `RabbitMessagingTemplate`. A `MessageConverter` bean is
  applied to the template and the default listener factory, and every `Queue`
  bean is declared on the broker.
- **Boot defaults:** `template.retry.enabled` false; `listener.type` simple;
  `listener.simple.retry.enabled` false; `listener.simple.missing-queues-fatal`
  true; `publisher-returns` false; `publisher-confirm-type` unset (no
  confirms); `requested-channel-max` 2047; `max-inbound-message-body-size`
  64MB; `connection-timeout` has no Boot default (the client's applies), and
  0 waits forever.
- **Spring AMQP listener container defaults:** `acknowledgeMode` AUTO (the
  container acks after the listener returns and rejects if it throws),
  `defaultRequeueRejected` true, `prefetchCount` 250 (1 restores the pre-2.0
  behaviour), `ConditionalRejectingErrorHandler` as the error handler.
- **Broker users:** a fresh node creates `guest`/`guest` with full permissions
  on `/`, and `loopback_users` lists `guest` by default, so it may log in only
  over loopback.
- **Official Docker image:** the image is `rabbitmq`; `-management` tags add
  the management plugin, and `-alpine` tags are musl-based. It declares no
  `HEALTHCHECK` (write one, see Operational behaviour). It ships
  `/etc/rabbitmq/conf.d/10-defaults.conf` with `loopback_users.guest = false`
  ("allow access to the guest user from anywhere on the network") under a
  header saying the defaults are not meant for production.
- **Image configuration goes in files.** `RABBITMQ_DEFAULT_USER`,
  `RABBITMQ_DEFAULT_PASS` and `RABBITMQ_DEFAULT_VHOST` still seed the first
  user (replacing `guest`) and vhost. From 3.9 the other Docker-specific
  variables (`RABBITMQ_SSL_*`, `RABBITMQ_VM_MEMORY_HIGH_WATERMARK` and the rest)
  are deprecated and ignored: set those values in `/etc/rabbitmq/rabbitmq.conf`.
  Enable plugins at build time with `rabbitmq-plugins enable --offline`, or
  mount `/etc/rabbitmq/enabled_plugins`. The Erlang cookie lives at
  `/var/lib/rabbitmq/.erlang.cookie`; supplied as a file or secret it needs the
  right owner and mode.
- **Node name and data directory.** The node name defaults to
  `rabbit@<hostname>`, and the database directory under `/var/lib/rabbitmq` (a
  declared volume) includes the node name. If a container's hostname changes
  (the engine gives every new container a random one), the node starts on an
  empty database beside the old one. Set the hostname explicitly
  (`--hostname`, or `hostname:` in Compose) and mount `/var/lib/rabbitmq` on a
  named volume.
- **Ports.** 5672 serves AMQP 0-9-1 (5671 with TLS). The management plugin
  serves its UI and HTTP API on 15672 (an HTTPS listener can be configured);
  it does not speak AMQP. Publish only what clients need: the management port
  is an administrative surface.

## Core API / usage shape
- **Exchanges** route by type: direct (exact routing key), topic (routing-key
  patterns), fanout (all bound queues) and headers (message attributes).
  Bindings connect an exchange to a queue, so routing changes are binding
  changes, not producer code.
- **Send** with `AmqpTemplate`/`RabbitTemplate.convertAndSend(...)`; **receive**
  with `@RabbitListener(queues = "...")` on a bean. Boot supplies a
  `SimpleRabbitListenerContainerFactory`, and its configurer builds more
  factories with the same settings.
- **Acknowledgement:** with manual or container-managed acks a message is
  removed only after the consumer confirms it, so a crash mid-work redelivers
  instead of losing it.
- **Publisher confirms and returns:** `publisherConfirmType` `CORRELATED` and
  `publisherReturns` true on the connection factory (Boot:
  `spring.rabbitmq.publisher-confirm-type=correlated`,
  `publisher-returns=true`); returns also need `mandatory`
  (`spring.rabbitmq.template.mandatory`). The broker confirms an unroutable
  message once it knows no queue matches (with `mandatory`, a `basic.return`
  comes first), and a routable one once every queue has accepted it.
- **Queue types:** classic (single replica on 4.x), quorum (replicated, Raft)
  and streams.
- **Dead-letter exchanges** capture rejected, expired and over-limit messages,
  so poison messages are quarantined instead of blocking a queue.
- **Peeking at a queue through the management HTTP API.** `POST
  /api/queues/<vhost>/<name>/get` takes `{"count":N,"ackmode":…,"encoding":"auto"|"base64","truncate":bytes}`;
  it is a POST because it changes the queue. `ackmode` `ack_requeue_true` or
  `reject_requeue_true` requeues the messages; `ack_requeue_false` or
  `reject_requeue_false` removes them. Every key except `truncate` is
  mandatory. Upstream says the endpoint is for diagnostics and does not
  implement reliable delivery: an administrator's tool, never a messaging API.
  Not recorded: whether a requeuing peek counts toward a quorum queue's
  delivery limit.

## Idioms & best practices
- Prefer Spring AMQP or Spring Cloud Stream to the raw client for ordinary
  producers and consumers; drop to the raw client only for what the
  abstraction cannot express.
- Delete `guest` in production and create users with generated credentials
  (CLI, definitions file or HTTP API): one user per application, and a vhost
  per tenant or environment where there are several.
- Use quorum queues or streams for data that must survive a node failure.
- Configure a dead-letter exchange (by policy) for queues whose consumers can
  fail, and keep consumers idempotent: delivery is at least once, and a
  producer using confirms retransmits unconfirmed messages, which can
  duplicate.
- Monitor with Prometheus and Grafana; the management UI keeps recent data only
  ("hours, not days or months").
- **Memory and disk alarms.** By default the broker blocks publishers above
  60% of the memory it detects (`vm_memory_high_watermark.relative = 0.6`);
  the production checklist recommends a relative value between 0.4 and 0.7,
  leaving the OS at least 30% of memory. In a container the node does not
  always detect the cgroup limit, so a relative watermark can be computed from
  host memory: upstream recommends an absolute threshold in containers
  (`vm_memory_high_watermark.absolute`), or
  `total_memory_available_override_value` so the relative figure uses the real
  limit. `disk_free_limit` defaults to 50MB, which upstream calls fit for
  development; the recommended production minimum is about the memory high
  watermark (`disk_free_limit.absolute = 4G` with a 4GB watermark, say).
  Observed in practice: a broker with a Compose `mem_limit` and no watermark
  computed its watermark from the host, reached its container limit and was
  OOM-killed instead of applying back pressure.
- **Production checklist sizing.** At least 50K open file descriptors for the
  broker user (sizing rule: 2 × the 95th-percentile concurrent connections +
  the total number of queues); at least 4 CPU cores and 4 GiB RAM per node,
  with 256 MiB of memory kept free; heartbeat timeouts not below 5 seconds.
  Avoid short-lived connections; a node with high connection churn needs
  kernel TCP tuning.

## General pitfalls
- **Infinite redelivery by default in Spring AMQP.** With retries off, a
  listener exception requeues the message and it is redelivered forever. Stop
  it with `defaultRequeueRejected=false` (Boot
  `listener.simple.default-requeue-rejected`) or by throwing
  `AmqpRejectAndDontRequeueException`. With retries on, exhaustion uses
  `RejectAndDontRequeueRecoverer`: the message is rejected and dropped, or
  dead-lettered if the queue has a DLX.
- `ConditionalRejectingErrorHandler` rejects irrecoverable errors (a
  `MessageConversionException`, say) without requeue, and a message carrying
  an `x-death` header that fails fatally is logged and discarded.
- **Autoack loses messages.** Broker "autoack" (Spring AMQP `NONE`) loses
  in-flight messages when the channel closes and has no prefetch bound, so a
  consumer can be flooded. Spring AMQP's `AUTO` is not autoack.
- **A passive declare fails on a cold broker.** `queueDeclarePassive` closes
  the channel with `404 NOT_FOUND` when the queue does not exist yet, and a
  listener on a missing queue stops start-up while `missing-queues-fatal` is
  true. When the producer declares its topology only on
  first use, the consumer crash-loops until then. Declare the queue, exchange
  and binding on the consumer side as well, as `Queue`, `Exchange` and
  `Binding` beans; declaring them again is idempotent while the arguments
  match.
- **Remote `guest` in containers.** A broker from the official Docker image
  accepts remote `guest` logins unless the image default is overridden.
- **A container hostname change looks like data loss.** The node's database
  directory is keyed by its node name, which follows the hostname (Install,
  "Node name and data directory").
- **Quorum delivery limit.** On 4.x a quorum queue's default delivery limit is
  20; past it a message is dropped, or dead-lettered if a DLX is configured.
  `-1` disables the limit, which upstream advises against.
- **Mirroring policies do nothing on 4.x.** An `ha-mode`/`ha-params` policy
  mirrors nothing; quorum queues are the replicated type.
- **Ordering.** Prefetch 250 raises the chance of out-of-order processing, and
  ordering across several consumers on one queue is never guaranteed.
- **Unbounded queues** with no dead-letter path let one unprocessable message or
  a slow consumer build a backlog that degrades the broker.

## Testing
- `org.springframework.amqp:spring-rabbit-test`: `@SpringRabbitTest` adds the
  infrastructure beans; `@RabbitListenerTest` with `RabbitListenerTestHarness`
  spies on or captures listener calls; `TestRabbitTemplate` tests listeners
  without a broker.
- Boot with Testcontainers: a `RabbitMQContainer` with `@ServiceConnection`
  supplies the connection details.

## Security defaults
- Broker: `guest` is loopback-only; setting `loopback_users = none` "will
  dramatically reduce the security of the cluster". The official Docker image
  reverses the loopback default. In production, delete `guest`.
- **Anonymous login is on by default: turn it off.** The broker offers the
  `ANONYMOUS` SASL mechanism by default (`auth_mechanisms` = PLAIN, AMQPLAIN,
  ANONYMOUS); an unauthenticated client is logged in as `anonymous_login_user`
  / `anonymous_login_pass`, both `guest` by default. Upstream says to remove it
  in production: list only `auth_mechanisms.1 = PLAIN` and
  `auth_mechanisms.2 = AMQPLAIN`, and set `anonymous_login_user = none`.
- Boot's client defaults to `guest`/`guest`; set credentials explicitly.
- Spring AMQP Java deserialization is closed by default: `SimpleMessageConverter`
  and `SerializerMessageConverter` deserialize
  `application/x-java-serialized-object` only for classes on an allowed list
  that is empty by default (a `SecurityException` otherwise).
  `allowedListPatterns` opens it, and so does the system property
  `spring.amqp.deserialization.trust.all` (or the environment variable
  `SPRING_AMQP_DESERIALIZATION_TRUST_ALL`), which is not a Boot property;
  keep it closed for untrusted producers.
- Management UI access is governed by user tags; HTTPS, HSTS and CSP are
  available, not default. Port 15672 is an administrative surface: do not
  publish it where AMQP clients alone need 5672.

## Operational behaviour
- **Upgrades:** enable all stable feature flags before upgrading, or the
  upgrade may fail. Only the series-to-series jumps on the upgrade page are
  supported: a 3.x broker reaches 4.x only from the last 3.x series (3.13);
  3.13.x, 4.0.x and 4.1.x reach 4.2.x before 4.3.x or 4.4.x; 4.2.x goes
  directly to 4.3.x or 4.4.x; patch upgrades within a series are always
  supported. A 3.13 node with Khepri enabled cannot be upgraded to 4.x (use a
  blue-green deployment). The table grows with each series, so re-read the
  upgrade page at upgrade time. Rolling upgrades one node at a time are the
  recommended strategy. Observed in practice: a broker with no data volume
  survived an unsupported jump, because there was no state to migrate; that
  says nothing about a broker with data.
- **Alarms block publishers cluster-wide.** A memory or disk alarm on one node
  blocks publishing connections across the cluster (thresholds under Idioms).
- **Health checks: pick what the check proves.** Upstream ranks checks in
  stages: `rabbitmq-diagnostics ping` (stage 1) proves only that the runtime
  answers; `check_running` and `check_local_alarms` (stage 3) prove the
  application runs with no alarm in effect; `check_port_connectivity` (stage
  4) opens a TCP connection to every discovered listener and includes stage 3.
  A higher stage is more opinionated and gives more false positives, and each
  CLI run joins the Erlang distribution, which has a cost. Upstream's
  Kubernetes Operator uses a plain TCP check on the AMQP port as readiness and
  defines no liveness probe. Observed in practice: `ping` as the Compose
  healthcheck released `depends_on: service_healthy` dependents before the
  AMQP listener accepted connections, and clients logged broker-unreachable
  errors until it did; `check_port_connectivity` fixed it, because it cannot
  pass while 5672 is closed.
- **First boot needs a start period.** On a first boot the node initialises
  its data directory, so a short healthcheck window marks a broker that is
  still starting as unhealthy, and `compose up` fails with "dependency failed
  to start: container … is unhealthy". Give the healthcheck a `start_period`
  sized for a first boot and a short `start_interval`
  ([`container/docker-compose.md`](../container/docker-compose.md), startup
  order and health).
- **Clustering in containers** (peer discovery, quorum-queue placement,
  partition handling beyond "odd node count; `pause_minority` when in doubt")
  is not covered on this page.
- **4.0 start failures from config:** `classic_queue.default_version = 1` and
  the removed `cluster_formation.randomized_startup_delay_range.*` keys stop a
  4.0 node from starting.
- Quorum queues cap consumer prefetch at 2,000.
- The Boot template `retry` covers connection loss on send and is off by
  default.

## Interop
- Spring Cloud Stream's Rabbit binder reuses Boot's `ConnectionFactory` and
  defaults to classic queues ([`spring-cloud-stream.md`](./spring-cloud-stream.md)).
- Micrometer and Brave instrumentation for Spring Rabbit is BOM-managed; the
  Prometheus plugin exports broker metrics.

## Major lines
### Broker 3.x to 4.x
- Classic queue mirroring removed (mirroring policy keys have no effect;
  classic queues are single-replica); quorum queues get a default delivery
  limit of 20 (it was unlimited); the broker no longer interprets an
  `x-death` header republished by a client; the CQv1 storage format is gone.
- Later 4.x series replace the two-level quorum priority scheme with strict
  priorities and change what counts as a delivery attempt: only genuine
  failures (channel crash, reject, `delivery-failed`), with `x-acquired-count`
  tracking assignments.

### Spring AMQP with Boot
- Spring AMQP majors follow Boot: 2 with Boot 2, 3 with Boot 3, 4 with Boot 4.
  The 4 line adds a generic AMQP 1.0 client module (`spring-amqp-client`).
- Boot 4 names the listener retry key
  `spring.rabbitmq.listener.simple.retry.max-retries` ("maximum number of retry
  attempts", default 3), where Boot 3 has `...retry.max-attempts` ("maximum
  number of attempts", default 3); upstream does not say whether the total
  attempt count changed. Boot 4 moves the auto-configuration to
  `org.springframework.boot.amqp.autoconfigure`.

## Upstream docs
- https://www.rabbitmq.com/docs
- https://www.rabbitmq.com/docs/upgrade
- https://www.rabbitmq.com/docs/production-checklist
- https://www.rabbitmq.com/docs/monitoring (health check stages)
- https://www.rabbitmq.com/docs/memory; https://www.rabbitmq.com/docs/disk-alarms
- https://www.rabbitmq.com/docs/access-control (anonymous login)
- https://www.rabbitmq.com/docs/management
- https://hub.docker.com/_/rabbitmq
- https://www.rabbitmq.com/docs/queues
- https://www.rabbitmq.com/release-information
- https://docs.spring.io/spring-amqp/reference/
- https://docs.spring.io/spring-amqp/reference/amqp/containerAttributes.html
- https://docs.spring.io/spring-boot/reference/messaging/amqp.html
