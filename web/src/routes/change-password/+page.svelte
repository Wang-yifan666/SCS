<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import type { Profile } from '../../lib/api/auth';
	import { changePassword } from '../../lib/api/auth';
	import { errorMessage as describeError, isAuthExpired } from '../../lib/api/client';
	import { homePathFor, ROLE_LABELS } from '../../lib/auth/roles';
	import { clearSession, requireSession, updateSessionUser } from '../../lib/auth/session';
	import AppHeader from '../../lib/components/AppHeader.svelte';

	let user = $state<Profile | null>(null);
	let token = '';
	let bootError = $state('');
	let currentPassword = $state('');
	let newPassword = $state('');
	let confirmPassword = $state('');
	let showPasswords = $state(false);
	let submitting = $state(false);
	let feedback = $state('');

	onMount(() => {
		void boot();
	});

	async function boot() {
		bootError = '';

		try {
			const session = await requireSession();
			if (!session) {
				await goto(resolve('/'), { replaceState: true });
				return;
			}
			token = session.token;
			user = session.user;
		} catch (cause) {
			if (isAuthExpired(cause)) {
				clearSession();
				await goto(resolve('/'), { replaceState: true });
				return;
			}
			bootError = describeError(cause, '无法校验登录状态，请稍后重试。');
		}
	}

	async function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		if (submitting || !user) return;

		feedback = '';

		if (!user.must_change_password) {
			if (!currentPassword) {
				feedback = '请输入当前密码。';
				return;
			}
			if (newPassword === currentPassword) {
				feedback = '新密码不能与当前密码相同。';
				return;
			}
		}
		if ([...newPassword].length < 8 || [...newPassword].length > 128 || !newPassword.trim()) {
			feedback = '新密码需为 8–128 个字符，且不能全为空白。';
			return;
		}
		if (newPassword !== confirmPassword) {
			feedback = '两次输入的新密码不一致。';
			return;
		}

		submitting = true;

		try {
			const updated = await changePassword(
				token,
				user.must_change_password ? null : currentPassword,
				newPassword
			);
			updateSessionUser(updated);
			await goto(resolve(homePathFor(updated.kind)), { replaceState: true });
		} catch (cause) {
			if (isAuthExpired(cause)) {
				clearSession();
				await goto(resolve('/'), { replaceState: true });
				return;
			}
			feedback = describeError(cause, '修改密码失败，请稍后重试。');
		} finally {
			submitting = false;
		}
	}

	async function signOut() {
		clearSession();
		await goto(resolve('/'), { replaceState: true });
	}
</script>

<svelte:head>
	<title>修改密码 · SCS Student Course System</title>
	<meta name="description" content="修改 SCS 账号密码，首次登录时必须先修改初始密码。" />
</svelte:head>

{#if user}
	<div class="min-h-screen overflow-hidden bg-midnight text-foreground">
		<div class="page-aura pointer-events-none fixed inset-0" aria-hidden="true"></div>
		<div class="page-grid pointer-events-none fixed inset-0" aria-hidden="true"></div>

		<div class="relative z-10 min-h-screen">
			<AppHeader {user} homeHref={homePathFor(user.kind)} />

			<main class="mx-auto flex w-full max-w-2xl flex-col px-5 py-10 sm:px-8 lg:py-14">
				<section
					class="rounded-[28px] border border-line bg-surface p-6 shadow-[var(--shadow-panel)] sm:p-8"
				>
					<span class="mb-5 block h-px w-10 bg-accent" aria-hidden="true"></span>
					<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">
						{user.must_change_password ? 'First sign-in' : 'Account security'}
					</p>
					<h1 class="mt-3 text-2xl font-semibold tracking-tight text-foreground sm:text-[28px]">
						{user.must_change_password ? '请修改初始密码' : '修改密码'}
					</h1>
					<p class="mt-3 text-sm leading-6 text-muted">
						{#if user.must_change_password}
							你正在使用初始密码登录。必须先设置新密码，之后才能进入{ROLE_LABELS[user.kind]}工作台。
						{:else}
							修改当前账号的登录密码。修改成功后，其他页面会继续使用当前登录状态。
						{/if}
					</p>

					<div
						class="mt-6 rounded-xl border border-accent/20 bg-midnight px-4 py-3 text-xs leading-5 text-muted"
					>
						<span class="font-medium text-foreground">{user.full_name}</span>
						<span class="mx-1.5 text-muted/50">·</span>
						<span>{ROLE_LABELS[user.kind]}</span>
						<span class="mx-1.5 text-muted/50">·</span>
						<code class="font-mono text-foreground">{user.uid}</code>
						{#if user.must_change_password}
							<p class="mt-1.5">
								初始密码规则：<code class="font-mono text-foreground">
									STGU@&lt;uid&gt;
								</code>（当前账号为
								<code class="font-mono text-foreground">STGU@{user.uid}</code>）。
							</p>
						{/if}
					</div>

					<form
						class="mt-6 space-y-5"
						aria-busy={submitting}
						method="post"
						novalidate
						onsubmit={handleSubmit}
					>
						{#if !user.must_change_password}
							<div>
								<label for="current-password" class="mb-2 block text-xs font-medium text-muted">
									当前密码
								</label>
								<input
									id="current-password"
									name="current-password"
									type={showPasswords ? 'text' : 'password'}
									bind:value={currentPassword}
									oninput={() => (feedback = '')}
									disabled={submitting}
									autocomplete="current-password"
									placeholder="请输入当前密码"
									class="h-12 w-full rounded-xl border border-line bg-midnight px-4 text-sm text-foreground transition-colors placeholder:text-muted/50 focus:border-accent/70 focus:ring-2 focus:ring-accent/20 focus:outline-none disabled:cursor-not-allowed disabled:opacity-70"
								/>
							</div>
						{/if}

						<div>
							<label for="new-password" class="mb-2 block text-xs font-medium text-muted">
								新密码
							</label>
							<input
								id="new-password"
								name="new-password"
								type={showPasswords ? 'text' : 'password'}
								bind:value={newPassword}
								oninput={() => (feedback = '')}
								disabled={submitting}
								autocomplete="new-password"
								placeholder="8–128 个字符"
								class="h-12 w-full rounded-xl border border-line bg-midnight px-4 text-sm text-foreground transition-colors placeholder:text-muted/50 focus:border-accent/70 focus:ring-2 focus:ring-accent/20 focus:outline-none disabled:cursor-not-allowed disabled:opacity-70"
							/>
							<p class="mt-1.5 text-[11px] leading-5 text-muted">
								新密码需为 8–128 个字符，不能与当前密码相同。
							</p>
						</div>

						<div>
							<label for="confirm-password" class="mb-2 block text-xs font-medium text-muted">
								确认新密码
							</label>
							<input
								id="confirm-password"
								name="confirm-password"
								type={showPasswords ? 'text' : 'password'}
								bind:value={confirmPassword}
								oninput={() => (feedback = '')}
								disabled={submitting}
								autocomplete="new-password"
								placeholder="再次输入新密码"
								class="h-12 w-full rounded-xl border border-line bg-midnight px-4 text-sm text-foreground transition-colors placeholder:text-muted/50 focus:border-accent/70 focus:ring-2 focus:ring-accent/20 focus:outline-none disabled:cursor-not-allowed disabled:opacity-70"
							/>
						</div>

						<label class="flex w-fit cursor-pointer items-center gap-2 text-xs text-muted">
							<input
								type="checkbox"
								bind:checked={showPasswords}
								disabled={submitting}
								class="h-4 w-4 rounded border-line bg-midnight accent-[var(--color-accent)]"
							/>
							显示密码
						</label>

						{#if feedback}
							<p
								id="change-password-error"
								role="alert"
								class="rounded-xl border border-danger/30 bg-danger/10 px-3.5 py-2.5 text-sm leading-5 text-danger"
							>
								{feedback}
							</p>
						{/if}

						<div class="flex flex-wrap items-center gap-3">
							<button
								type="submit"
								disabled={submitting}
								class="inline-flex h-12 min-w-36 items-center justify-center gap-2 rounded-xl bg-primary px-5 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:ring-offset-2 focus-visible:ring-offset-surface focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-70"
							>
								{#if submitting}
									<span
										class="h-4 w-4 rounded-full border-2 border-foreground/30 border-t-foreground motion-safe:animate-spin"
										aria-hidden="true"
									></span>
									正在保存…
								{:else}
									确认修改
								{/if}
							</button>
						</div>
					</form>
				</section>

				<p class="mt-5 text-center text-[11px] leading-5 text-muted">
					{#if user.must_change_password}
						首次改密不需要输入当前密码；如遇问题请联系管理员重置为默认初始密码。
					{:else}
						如果忘记当前密码，请联系管理员重置为默认初始密码。
					{/if}
				</p>
			</main>
		</div>
	</div>
{:else if bootError}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6">
		<div class="w-full max-w-md rounded-2xl border border-line bg-surface p-6 text-center">
			<p role="alert" class="text-sm leading-6 text-danger">{bootError}</p>
			<div class="mt-5 flex flex-wrap items-center justify-center gap-3">
				<button
					type="button"
					onclick={() => void boot()}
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
			正在校验登录状态…
		</p>
	</main>
{/if}
