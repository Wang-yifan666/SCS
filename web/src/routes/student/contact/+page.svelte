<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import type { Profile } from '../../../lib/api/auth';
	import {
		errorMessage as describeError,
		isAuthExpired,
		isPasswordChangeRequired
	} from '../../../lib/api/client';
	import { updateContact } from '../../../lib/api/student';
	import { homePathFor, ROLE_LABELS } from '../../../lib/auth/roles';
	import { clearSession, requireSession, updateSessionUser } from '../../../lib/auth/session';
	import AppHeader from '../../../lib/components/AppHeader.svelte';
	import StudentNav from '../../../lib/components/StudentNav.svelte';
	import { validateContact } from '../../../lib/student/model';

	let user = $state<Profile | null>(null);
	let token = '';
	let booting = $state(true);
	let bootError = $state('');
	let phone = $state('');
	let email = $state('');
	let fieldErrors = $state<{ phone?: string; email?: string }>({});
	let notice = $state('');
	let error = $state('');
	let saving = $state(false);

	onMount(() => {
		void boot();
	});

	async function redirectOnAuthFailure(cause: unknown): Promise<boolean> {
		if (isPasswordChangeRequired(cause)) {
			await goto(resolve('/change-password'), { replaceState: true });
			return true;
		}
		if (isAuthExpired(cause)) {
			clearSession();
			await goto(resolve('/'), { replaceState: true });
			return true;
		}
		return false;
	}

	async function signOut() {
		clearSession();
		await goto(resolve('/'), { replaceState: true });
	}

	async function boot() {
		bootError = '';
		booting = true;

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
			if (session.user.kind !== 'STU') {
				await goto(resolve(homePathFor(session.user.kind)), { replaceState: true });
				return;
			}

			token = session.token;
			user = session.user;
			phone = session.user.phone ?? '';
			email = session.user.email ?? '';
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			bootError = describeError(cause, '无法加载联系方式，请稍后重试。');
		} finally {
			booting = false;
		}
	}

	function resetForm() {
		if (saving) return;
		phone = user?.phone ?? '';
		email = user?.email ?? '';
		fieldErrors = {};
		error = '';
	}

	async function handleSubmit() {
		if (!user || saving) return;
		notice = '';
		error = '';

		const result = validateContact(phone, email);
		phone = result.phone;
		email = result.email;
		fieldErrors = result.errors;
		if (result.errors.phone || result.errors.email) return;

		saving = true;
		try {
			const contact = await updateContact(token, {
				phone: result.phone,
				email: result.email
			});
			phone = contact.phone ?? '';
			email = contact.email ?? '';

			const updated = updateSessionUser({
				...user,
				phone: contact.phone,
				email: contact.email
			});
			if (updated) user = updated.user;

			notice = '联系方式已保存。';
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '保存联系方式失败，请稍后重试。');
		} finally {
			saving = false;
		}
	}
</script>

<svelte:head>
	<title>联系方式 · SCS Student Course System</title>
	<meta name="description" content="修改学生账号的手机号和邮箱。" />
</svelte:head>

{#if booting}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="flex items-center gap-3 text-sm">
			<span
				class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
				aria-hidden="true"
			></span>
			正在加载联系方式…
		</p>
	</main>
{:else if bootError}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6">
		<div class="w-full max-w-md rounded-3xl border border-line bg-surface p-7">
			<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">
				Student services
			</p>
			<h1 class="mt-2 text-xl font-semibold text-foreground">无法加载联系方式</h1>
			<p role="alert" class="mt-3 text-sm leading-6 text-danger">{bootError}</p>
			<div class="mt-6 flex flex-wrap gap-3">
				<button
					type="button"
					onclick={() => void boot()}
					class="inline-flex h-10 items-center justify-center rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:ring-offset-2 focus-visible:ring-offset-surface focus-visible:outline-none"
				>
					重试
				</button>
				<button
					type="button"
					onclick={() => void signOut()}
					class="inline-flex h-10 items-center justify-center rounded-xl border border-line px-4 text-sm font-medium text-muted transition-colors hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
				>
					返回登录
				</button>
			</div>
		</div>
	</main>
{:else if user}
	<div class="min-h-screen bg-midnight text-foreground">
		<div class="page-aura pointer-events-none fixed inset-0" aria-hidden="true"></div>
		<div class="page-grid pointer-events-none fixed inset-0" aria-hidden="true"></div>

		<div class="relative z-10 min-h-screen">
			<AppHeader {user} homeHref="/dashboard" />

			<main class="mx-auto w-full max-w-[1180px] px-5 py-7 sm:px-8 lg:py-10">
				<StudentNav active="contact" />

				<header class="mt-6">
					<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">
						Student services
					</p>
					<h1 class="mt-2 text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
						联系方式
					</h1>
					<p class="mt-3 max-w-2xl text-sm leading-6 text-muted sm:text-[15px]">
						更新账号的手机号和邮箱。留空保存会清空对应字段；手机号需为 7–15 位数字，可带一个前导 +。
					</p>
				</header>

				{#if notice}
					<div
						role="status"
						class="mt-5 rounded-2xl border border-success/30 bg-success/10 px-4 py-3 text-sm text-success"
					>
						{notice}
					</div>
				{/if}
				{#if error}
					<div
						role="alert"
						class="mt-5 rounded-2xl border border-danger/30 bg-danger/10 px-4 py-3 text-sm text-danger"
					>
						{error}
					</div>
				{/if}

				<div class="mt-6 grid gap-6 lg:grid-cols-12">
					<section
						class="rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6 lg:col-span-8"
					>
						<h2 class="text-base font-semibold text-foreground">修改联系方式</h2>
						<p class="mt-1 text-xs text-muted">保存后会立即同步到当前登录会话。</p>

						<form
							class="mt-5 space-y-4"
							novalidate
							onsubmit={(event) => {
								event.preventDefault();
								void handleSubmit();
							}}
						>
							<div>
								<label for="contact-phone" class="text-xs font-medium text-foreground">
									手机号
								</label>
								<input
									id="contact-phone"
									type="tel"
									bind:value={phone}
									disabled={saving}
									autocomplete="tel"
									placeholder="例如 +8613800000000"
									aria-invalid={fieldErrors.phone ? 'true' : undefined}
									aria-describedby={fieldErrors.phone ? 'phone-hint phone-error' : 'phone-hint'}
									class="mt-2 h-10 w-full rounded-xl border bg-midnight/50 px-3 text-sm text-foreground placeholder:text-muted/50 focus-visible:ring-2 focus-visible:ring-accent/30 focus-visible:outline-none disabled:opacity-60 {fieldErrors.phone
										? 'border-danger/60'
										: 'border-line/70 focus:border-accent/50'}"
								/>
								<p id="phone-hint" class="mt-1 text-[11px] leading-5 text-muted">
									7–15 位数字，可带一个前导 +；留空保存会清空手机号。
								</p>
								{#if fieldErrors.phone}
									<p id="phone-error" role="alert" class="mt-1 text-[11px] text-danger">
										{fieldErrors.phone}
									</p>
								{/if}
							</div>

							<div>
								<label for="contact-email" class="text-xs font-medium text-foreground">
									邮箱
								</label>
								<input
									id="contact-email"
									type="email"
									bind:value={email}
									disabled={saving}
									autocomplete="email"
									placeholder="student@example.org"
									aria-invalid={fieldErrors.email ? 'true' : undefined}
									aria-describedby={fieldErrors.email ? 'email-hint email-error' : 'email-hint'}
									class="mt-2 h-10 w-full rounded-xl border bg-midnight/50 px-3 text-sm text-foreground placeholder:text-muted/50 focus-visible:ring-2 focus-visible:ring-accent/30 focus-visible:outline-none disabled:opacity-60 {fieldErrors.email
										? 'border-danger/60'
										: 'border-line/70 focus:border-accent/50'}"
								/>
								<p id="email-hint" class="mt-1 text-[11px] leading-5 text-muted">
									最长 100 个字符；留空保存会清空邮箱。
								</p>
								{#if fieldErrors.email}
									<p id="email-error" role="alert" class="mt-1 text-[11px] text-danger">
										{fieldErrors.email}
									</p>
								{/if}
							</div>

							<div class="flex flex-wrap gap-2 pt-1">
								<button
									type="submit"
									disabled={saving}
									class="inline-flex h-10 items-center justify-center rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:ring-offset-2 focus-visible:ring-offset-surface focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
								>
									{saving ? '保存中…' : '保存联系方式'}
								</button>
								<button
									type="button"
									onclick={resetForm}
									disabled={saving}
									class="inline-flex h-10 items-center justify-center rounded-xl border border-line px-4 text-sm font-medium text-muted transition-colors hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
								>
									重置修改
								</button>
							</div>
						</form>
					</section>

					<aside
						class="rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6 lg:col-span-4"
					>
						<h2 class="text-base font-semibold text-foreground">账号信息</h2>
						<dl class="mt-4 space-y-3 text-xs">
							<div class="flex items-start justify-between gap-3">
								<dt class="text-muted">姓名</dt>
								<dd class="text-right font-medium text-foreground">{user.full_name}</dd>
							</div>
							<div class="flex items-start justify-between gap-3">
								<dt class="text-muted">账号</dt>
								<dd class="text-right font-mono font-medium text-foreground">{user.uid}</dd>
							</div>
							<div class="flex items-start justify-between gap-3">
								<dt class="text-muted">角色</dt>
								<dd class="text-right font-medium text-foreground">
									{ROLE_LABELS[user.kind]}
								</dd>
							</div>
							<div class="border-t border-line/60 pt-3">
								<dt class="text-muted">当前已保存</dt>
								<dd class="mt-2 space-y-2">
									<p
										class="rounded-xl border border-line/60 bg-midnight/30 px-3 py-2 text-foreground"
									>
										<span class="text-[10px] text-muted">手机号</span>
										<span class="mt-0.5 block break-all">{user.phone ?? '未填写'}</span>
									</p>
									<p
										class="rounded-xl border border-line/60 bg-midnight/30 px-3 py-2 text-foreground"
									>
										<span class="text-[10px] text-muted">邮箱</span>
										<span class="mt-0.5 block break-all">{user.email ?? '未填写'}</span>
									</p>
								</dd>
							</div>
						</dl>
						<p class="mt-4 text-[11px] leading-5 text-muted">
							这里只允许修改联系方式；姓名、学号和角色由管理员维护。
						</p>
					</aside>
				</div>
			</main>
		</div>
	</div>
{:else}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="flex items-center gap-3 text-sm">
			<span
				class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
				aria-hidden="true"
			></span>
			正在加载联系方式…
		</p>
	</main>
{/if}
