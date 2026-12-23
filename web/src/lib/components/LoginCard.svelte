<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { login } from '../api/auth';
	import { ApiError, errorMessage as describeError } from '../api/client';
	import { homePathFor } from '../auth/roles';
	import { readSession, saveLoginSession } from '../auth/session';

	let username = $state('');
	let password = $state('');
	let showPassword = $state(false);
	let loading = $state(false);
	let hydrated = $state(false);
	let feedback = $state('');

	onMount(() => {
		const existing = readSession();
		hydrated = true;

		if (existing) {
			const destination = existing.user.must_change_password
				? '/change-password'
				: homePathFor(existing.user.kind);
			void goto(resolve(destination), { replaceState: true });
		}
	});

	function clearFeedback() {
		feedback = '';
	}

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		if (loading) return;

		const trimmedUsername = username.trim();
		if (!trimmedUsername) {
			feedback = '请输入用户名。';
			return;
		}
		if (/^STGU@/i.test(trimmedUsername)) {
			feedback = '初始密码应填在“密码”栏；用户名请填写学号或工号（例如 2501、A01）。';
			return;
		}
		if (!/^[A-Za-z0-9_-]{1,20}$/.test(trimmedUsername)) {
			feedback = '用户名格式不正确：请填写 1–20 位学号或工号（字母、数字、下划线或短横线）。';
			return;
		}

		if (!password.trim()) {
			feedback = '请输入密码。';
			return;
		}
		const passwordLength = [...password].length;
		if (passwordLength < 6 || passwordLength > 128) {
			feedback = '密码长度需为 6–128 个字符。';
			return;
		}

		loading = true;
		feedback = '';

		try {
			const result = await login(trimmedUsername, password);
			saveLoginSession(result);
			const destination = result.user.must_change_password
				? '/change-password'
				: homePathFor(result.user.kind);
			await goto(resolve(destination));
		} catch (cause) {
			if (cause instanceof ApiError && cause.code === 'INVALID_INPUT') {
				feedback = '用户名或密码格式不正确：用户名填写学号/工号，密码长度需为 6–128 个字符。';
			} else {
				feedback = describeError(cause, '登录失败，请稍后重试。');
			}
		} finally {
			loading = false;
		}
	}
</script>

<section
	aria-labelledby="login-heading"
	class="w-full rounded-[28px] border border-line bg-surface p-6 shadow-[var(--shadow-panel)] sm:p-8"
>
	<span class="mb-5 block h-px w-10 bg-accent" aria-hidden="true"></span>

	<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">Sign in</p>
	<h2
		id="login-heading"
		class="mt-3 text-2xl font-semibold tracking-tight text-foreground sm:text-[28px]"
	>
		欢迎回来
	</h2>
	<p class="mt-2 text-sm leading-6 text-muted">使用你的 SCS 账号进入课程工作区。</p>

	<div
		class="mt-6 rounded-xl border border-accent/20 bg-midnight px-4 py-3 text-xs leading-5 text-muted"
	>
		<span class="font-medium text-accent">初始密码</span>
		<span class="mx-1.5 text-muted/50">·</span>
		<code class="font-mono text-foreground">STGU@&lt;uid&gt;</code>
		<p class="mt-1.5">
			用户名填学号/工号；初始密码填在下方密码栏。例如 A01 →
			<code class="font-mono text-foreground">STGU@A01</code>，2501 →
			<code class="font-mono text-foreground">STGU@2501</code>。首次登录后必须先修改密码。
		</p>
	</div>

	<form class="mt-6 space-y-5" aria-busy={loading} method="post" novalidate onsubmit={handleSubmit}>
		<div>
			<label for="username" class="mb-2 block text-xs font-medium text-muted">用户名</label>
			<div class="relative">
				<span
					class="pointer-events-none absolute inset-y-0 left-4 flex items-center text-muted"
					aria-hidden="true"
				>
					<svg
						class="h-[18px] w-[18px]"
						viewBox="0 0 24 24"
						fill="none"
						stroke="currentColor"
						stroke-width="1.8"
						stroke-linecap="round"
						stroke-linejoin="round"
					>
						<path d="M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2" />
						<circle cx="12" cy="7" r="4" />
					</svg>
				</span>
				<input
					id="username"
					name="username"
					type="text"
					bind:value={username}
					oninput={clearFeedback}
					disabled={!hydrated || loading}
					autocomplete="username"
					autocapitalize="none"
					spellcheck="false"
					placeholder="学号/工号，例如 2501"
					class="h-12 w-full rounded-xl border border-line bg-midnight pr-4 pl-11 text-sm text-foreground transition-colors placeholder:text-muted/50 focus:border-accent/70 focus:ring-2 focus:ring-accent/20 focus:outline-none disabled:cursor-not-allowed disabled:opacity-70"
				/>
			</div>
		</div>

		<div>
			<label for="password" class="mb-2 block text-xs font-medium text-muted">密码</label>
			<div class="relative">
				<span
					class="pointer-events-none absolute inset-y-0 left-4 flex items-center text-muted"
					aria-hidden="true"
				>
					<svg
						class="h-[18px] w-[18px]"
						viewBox="0 0 24 24"
						fill="none"
						stroke="currentColor"
						stroke-width="1.8"
						stroke-linecap="round"
						stroke-linejoin="round"
					>
						<rect x="3" y="11" width="18" height="11" rx="2" ry="2" />
						<path d="M7 11V7a5 5 0 0 1 10 0v4" />
					</svg>
				</span>
				<input
					id="password"
					name="password"
					type={showPassword ? 'text' : 'password'}
					bind:value={password}
					oninput={clearFeedback}
					disabled={!hydrated || loading}
					autocomplete="current-password"
					placeholder="请输入密码"
					class="h-12 w-full rounded-xl border border-line bg-midnight pr-12 pl-11 text-sm text-foreground transition-colors placeholder:text-muted/50 focus:border-accent/70 focus:ring-2 focus:ring-accent/20 focus:outline-none disabled:cursor-not-allowed disabled:opacity-70"
				/>
				<button
					type="button"
					disabled={!hydrated || loading}
					class="absolute inset-y-0 right-1 flex items-center rounded-lg px-2.5 text-muted transition-colors hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
					aria-label={showPassword ? '隐藏密码' : '显示密码'}
					aria-pressed={showPassword}
					onclick={() => (showPassword = !showPassword)}
				>
					{#if showPassword}
						<svg
							class="h-[18px] w-[18px]"
							viewBox="0 0 24 24"
							fill="none"
							stroke="currentColor"
							stroke-width="1.8"
							stroke-linecap="round"
							stroke-linejoin="round"
							aria-hidden="true"
						>
							<path
								d="M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.16 3.19m-6.72-1.07a3 3 0 1 1-4.24-4.24"
							/>
							<line x1="1" y1="1" x2="23" y2="23" />
						</svg>
					{:else}
						<svg
							class="h-[18px] w-[18px]"
							viewBox="0 0 24 24"
							fill="none"
							stroke="currentColor"
							stroke-width="1.8"
							stroke-linecap="round"
							stroke-linejoin="round"
							aria-hidden="true"
						>
							<path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z" />
							<circle cx="12" cy="12" r="3" />
						</svg>
					{/if}
				</button>
			</div>
		</div>

		{#if feedback}
			<p
				id="login-error"
				role="alert"
				class="rounded-xl border border-danger/30 bg-danger/10 px-3.5 py-2.5 text-sm leading-5 text-danger"
			>
				{feedback}
			</p>
		{/if}

		<button
			type="submit"
			disabled={!hydrated || loading}
			class="flex h-12 w-full items-center justify-center gap-2 rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:ring-offset-2 focus-visible:ring-offset-surface focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-70"
		>
			{#if loading}
				<svg
					class="h-4 w-4 motion-safe:animate-spin"
					viewBox="0 0 24 24"
					fill="none"
					stroke="currentColor"
					stroke-width="2"
					stroke-linecap="round"
					stroke-linejoin="round"
					aria-hidden="true"
				>
					<path d="M21 12a9 9 0 1 1-6.219-8.56" />
				</svg>
				<span>正在登录…</span>
			{:else}
				<span>登录</span>
			{/if}
		</button>
	</form>

	<div
		class="mt-6 flex flex-wrap items-center justify-between gap-3 border-t border-line/70 pt-5 text-xs text-muted"
	>
		<span>演示环境 · 真实账号登录</span>
		<a
			href={resolve('/status')}
			class="rounded-md text-accent transition-colors hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:ring-offset-2 focus-visible:ring-offset-surface focus-visible:outline-none"
		>
			系统状态
		</a>
	</div>
</section>
