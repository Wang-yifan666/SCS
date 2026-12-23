<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import type { Profile } from '../../lib/api/auth';
	import {
		errorMessage as describeError,
		isAuthExpired,
		isPasswordChangeRequired
	} from '../../lib/api/client';
	import { homePathFor, ROLE_LABELS, STATE_LABELS, workspaceTitle } from '../../lib/auth/roles';
	import { clearSession, requireSession } from '../../lib/auth/session';
	import AppHeader from '../../lib/components/AppHeader.svelte';

	let user = $state<Profile | null>(null);
	let loadError = $state('');

	onMount(() => {
		void loadWorkspace();
	});

	async function loadWorkspace() {
		loadError = '';

		try {
			const session = await requireSession();
			if (!session) {
				await goto(resolve('/'), { replaceState: true });
				return;
			}
			if (session.user.must_change_password) {
				await goto(resolve('/change-password'), { replaceState: true });
				return;
			}
			if (session.user.kind === 'STU' || session.user.kind === 'ADM') {
				await goto(resolve(homePathFor(session.user.kind)), { replaceState: true });
				return;
			}

			user = session.user;
		} catch (cause) {
			if (isAuthExpired(cause)) {
				clearSession();
				await goto(resolve('/'), { replaceState: true });
				return;
			}
			if (isPasswordChangeRequired(cause)) {
				await goto(resolve('/change-password'), { replaceState: true });
				return;
			}
			loadError = describeError(cause, '无法加载工作台，请稍后重试。');
		}
	}

	async function signOut() {
		clearSession();
		await goto(resolve('/'), { replaceState: true });
	}
</script>

<svelte:head>
	<title>工作台 · SCS Student Course System</title>
	<meta name="description" content="SCS 教师与辅导员账号的登录后工作台入口。" />
</svelte:head>

{#if user}
	<div class="min-h-screen bg-midnight text-foreground">
		<div class="page-aura pointer-events-none fixed inset-0" aria-hidden="true"></div>
		<div class="page-grid pointer-events-none fixed inset-0" aria-hidden="true"></div>

		<div class="relative z-10 min-h-screen">
			<AppHeader {user} homeHref={homePathFor(user.kind)} />

			<main class="mx-auto w-full max-w-5xl px-5 py-10 sm:px-8 lg:py-14">
				<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">
					{ROLE_LABELS[user.kind]} workspace
				</p>
				<h1 class="mt-3 text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
					{workspaceTitle(user.kind)}
				</h1>
				<p class="mt-4 max-w-2xl text-sm leading-6 text-muted sm:text-[15px]">
					欢迎，{user.full_name}。你的账号已经通过真实登录和强制改密校验，当前角色为
					{ROLE_LABELS[user.kind]}（<code class="font-mono text-foreground">{user.uid}</code>）。
				</p>

				<section
					class="mt-8 rounded-3xl border border-line bg-surface p-6 shadow-[var(--shadow-panel)] sm:p-8"
				>
					<div class="flex flex-wrap items-start justify-between gap-4">
						<div>
							<h2 class="text-lg font-semibold text-foreground">业务工作台尚未接入</h2>
							<p class="mt-2 max-w-2xl text-sm leading-6 text-muted">
								当前前端只完成了账号生命周期与管理员人员管理流程。{ROLE_LABELS[user.kind]}的业务页面
								（课程、成绩、名单等）将在后续接入真实接口；本页用于验证
								<code class="font-mono text-foreground">STGU@uid</code> 初始登录、强制改密和角色跳转。
							</p>
						</div>
						<span
							class="rounded-full border border-accent/25 bg-accent/10 px-3 py-1.5 text-[11px] font-medium text-accent"
						>
							登录与改密已接入
						</span>
					</div>

					<dl class="mt-7 grid gap-4 text-sm sm:grid-cols-2">
						<div class="rounded-2xl border border-line/70 bg-midnight/40 p-4">
							<dt class="text-xs text-muted">账号</dt>
							<dd class="mt-1 font-mono text-foreground">{user.uid}</dd>
						</div>
						<div class="rounded-2xl border border-line/70 bg-midnight/40 p-4">
							<dt class="text-xs text-muted">姓名</dt>
							<dd class="mt-1 text-foreground">{user.full_name}</dd>
						</div>
						<div class="rounded-2xl border border-line/70 bg-midnight/40 p-4">
							<dt class="text-xs text-muted">角色</dt>
							<dd class="mt-1 text-foreground">{ROLE_LABELS[user.kind]}</dd>
						</div>
						<div class="rounded-2xl border border-line/70 bg-midnight/40 p-4">
							<dt class="text-xs text-muted">账号状态</dt>
							<dd class="mt-1 text-foreground">{STATE_LABELS[user.state]}</dd>
						</div>
					</dl>

					<div class="mt-7 flex flex-wrap items-center gap-3">
						<a
							href={resolve('/change-password')}
							class="inline-flex h-10 items-center justify-center rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:outline-none"
						>
							修改密码
						</a>
						<a
							href={resolve('/status')}
							class="inline-flex h-10 items-center justify-center rounded-xl border border-line px-4 text-sm font-medium text-muted transition-colors hover:border-accent/40 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
						>
							查看系统状态
						</a>
					</div>
				</section>
			</main>
		</div>
	</div>
{:else if loadError}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6">
		<div class="w-full max-w-md rounded-2xl border border-line bg-surface p-6 text-center">
			<p role="alert" class="text-sm leading-6 text-danger">{loadError}</p>
			<div class="mt-5 flex flex-wrap items-center justify-center gap-3">
				<button
					type="button"
					onclick={() => void loadWorkspace()}
					class="inline-flex h-10 items-center justify-center rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:outline-none"
				>
					重试
				</button>
				<button
					type="button"
					onclick={signOut}
					class="inline-flex h-10 items-center justify-center rounded-xl border border-line px-4 text-sm font-medium text-muted transition-colors hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
				>
					返回登录
				</button>
			</div>
		</div>
	</main>
{:else}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="flex items-center gap-3 text-sm">
			<span
				class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
				aria-hidden="true"
			></span>
			正在加载工作台…
		</p>
	</main>
{/if}
