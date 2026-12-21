<script lang="ts">
	import { onMount } from 'svelte';
	import { resolve } from '$app/paths';
	import { getHealth, type HealthResponse } from '../../lib/api/health';
	import BrandMark from '../../lib/components/BrandMark.svelte';

	let health = $state<HealthResponse | null>(null);
	let error = $state<string | null>(null);
	let loading = $state(true);

	onMount(async () => {
		try {
			health = await getHealth();
		} catch (cause) {
			error = cause instanceof Error ? cause.message : '无法连接后端服务';
		} finally {
			loading = false;
		}
	});
</script>

<svelte:head>
	<title>系统状态 · SCS Student Course System</title>
	<meta name="description" content="查看 SCS 后端服务与数据库就绪状态。" />
</svelte:head>

<main class="relative min-h-screen overflow-hidden bg-midnight text-foreground">
	<div class="page-aura pointer-events-none absolute inset-0" aria-hidden="true"></div>
	<div class="page-grid pointer-events-none absolute inset-0" aria-hidden="true"></div>

	<div class="relative z-10 mx-auto max-w-5xl px-6 py-8 sm:px-10 lg:py-12">
		<header class="flex flex-wrap items-center justify-between gap-4">
			<BrandMark />
			<a
				href={resolve('/')}
				class="inline-flex items-center gap-2 rounded-full border border-line bg-surface px-4 py-2 text-xs font-medium text-muted transition-colors hover:border-primary/40 hover:text-foreground focus-visible:ring-2 focus-visible:ring-primary/50 focus-visible:ring-offset-2 focus-visible:ring-offset-midnight focus-visible:outline-none"
			>
				<span aria-hidden="true">←</span>
				返回登录
			</a>
		</header>

		<section class="mt-14 max-w-2xl sm:mt-16">
			<p class="text-[11px] font-semibold tracking-[0.28em] text-primary uppercase">
				System status
			</p>
			<h1 class="mt-3 text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
				系统状态
			</h1>
			<p class="mt-4 text-base leading-7 text-muted">
				实时检查后端服务与数据库就绪情况。登录页不依赖后端，可独立预览。
			</p>
		</section>

		<div class="mt-10 grid gap-4 md:grid-cols-2">
			<section class="rounded-2xl border border-line bg-surface p-6">
				<h2 class="text-sm font-semibold text-muted">后端服务</h2>
				{#if loading}
					<div class="mt-4 flex items-center gap-2.5 text-muted">
						<span class="h-2.5 w-2.5 rounded-full bg-primary motion-safe:animate-pulse"></span>
						<p>正在检查 /api/v1/health ...</p>
					</div>
				{:else if health}
					<div class="mt-4 flex items-center gap-2.5">
						<span class="h-2.5 w-2.5 rounded-full bg-success"></span>
						<p class="text-xl font-semibold text-foreground">运行正常</p>
					</div>
					<dl class="mt-5 space-y-2 text-sm text-muted">
						<div class="flex justify-between gap-4">
							<dt>服务</dt>
							<dd class="font-mono text-foreground">{health.service}</dd>
						</div>
						<div class="flex justify-between gap-4">
							<dt>版本</dt>
							<dd class="font-mono text-foreground">{health.version}</dd>
						</div>
					</dl>
				{:else}
					<div class="mt-4 flex items-center gap-2.5">
						<span class="h-2.5 w-2.5 rounded-full bg-danger"></span>
						<p class="text-xl font-semibold text-foreground">无法连接</p>
					</div>
					<p class="mt-4 text-sm leading-6 text-danger">{error}</p>
					<p class="mt-2 text-xs leading-5 text-muted">
						请确认后端正在运行，且返回统一的 <code class="font-mono">/api/v1/health</code> 响应格式。
					</p>
				{/if}
			</section>

			<section class="rounded-2xl border border-line bg-surface p-6">
				<h2 class="text-sm font-semibold text-muted">当前阶段</h2>
				<ul class="mt-4 space-y-2.5 text-sm leading-6 text-muted">
					<li class="flex gap-2"><span class="text-success">✓</span> 后端配置、连接池与就绪检查</li>
					<li class="flex gap-2"><span class="text-success">✓</span> 暗色登录入口与 Mock 认证</li>
					<li class="flex gap-2">
						<span class="text-accent">·</span> 真实认证与权限：下一阶段
					</li>
				</ul>
			</section>
		</div>

		<p class="mt-10 text-xs text-muted/60">SCS · Student Course System</p>
	</div>
</main>
