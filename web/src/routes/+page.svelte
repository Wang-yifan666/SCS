<script lang="ts">
	import { onMount } from 'svelte';
	import { getHealth, type HealthResponse } from '../lib/api/health';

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
	<title>SCS · Student Course System</title>
	<meta name="description" content="SCS（Student Course System）学生课程系统" />
</svelte:head>

<main class="min-h-screen bg-slate-50 text-slate-900">
	<div class="mx-auto flex min-h-screen max-w-4xl flex-col justify-center px-6 py-16">
		<div class="flex flex-col gap-4 sm:flex-row sm:items-center">
			<img src="/app-icon.png" alt="SCS" width="64" height="64" class="h-16 w-16 shrink-0" />
			<div>
				<p class="text-sm font-semibold tracking-[0.2em] text-blue-600">
					SCS · STUDENT COURSE SYSTEM
				</p>
				<h1 class="mt-2 text-4xl font-bold tracking-tight sm:text-5xl">学生课程系统</h1>
			</div>
		</div>
		<p class="mt-4 max-w-2xl text-base leading-7 text-slate-600">
			面向学生、教师、管理员与辅导员四类角色的学生课程管理平台。当前处于 Phase
			0，正在打通前后端基础链路。
		</p>

		<div class="mt-10 grid gap-4 sm:grid-cols-2">
			<section class="rounded-xl border border-slate-200 bg-white p-6 shadow-sm">
				<h2 class="text-sm font-semibold text-slate-500">后端服务</h2>
				{#if loading}
					<p class="mt-3 text-slate-500">正在检查 /api/v1/health ...</p>
				{:else if health}
					<div class="mt-3 flex items-center gap-2">
						<span class="h-2.5 w-2.5 rounded-full bg-emerald-500"></span>
						<p class="text-xl font-semibold">运行正常</p>
					</div>
					<dl class="mt-4 space-y-1 text-sm text-slate-600">
						<div class="flex justify-between gap-4">
							<dt>服务</dt>
							<dd class="font-mono">{health.service}</dd>
						</div>
						<div class="flex justify-between gap-4">
							<dt>版本</dt>
							<dd class="font-mono">{health.version}</dd>
						</div>
					</dl>
				{:else}
					<div class="mt-3 flex items-center gap-2">
						<span class="h-2.5 w-2.5 rounded-full bg-rose-500"></span>
						<p class="text-xl font-semibold">无法连接</p>
					</div>
					<p class="mt-3 text-sm text-rose-600">{error}</p>
					<p class="mt-2 text-xs text-slate-500">
						请先启动后端：<code>cd backend &amp;&amp; cargo run</code>
					</p>
				{/if}
			</section>

			<section class="rounded-xl border border-slate-200 bg-white p-6 shadow-sm">
				<h2 class="text-sm font-semibold text-slate-500">当前阶段</h2>
				<ul class="mt-4 space-y-2 text-sm text-slate-600">
					<li>✓ Rust · Axum 后端骨架</li>
					<li>✓ SvelteKit · Tailwind Web 骨架</li>
					<li>· 数据库契约与 API 契约已放入 docs/</li>
					<li>· 下一步：配置、认证与权限</li>
				</ul>
			</section>
		</div>

		<p class="mt-10 text-xs text-slate-400">Phase 0 · 项目骨架</p>
	</div>
</main>
