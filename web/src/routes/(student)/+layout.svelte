<script lang="ts">
	import { onMount } from 'svelte';
	import type { LayoutProps } from './$types';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { errorMessage as describeError } from '../../lib/api/client';
	import { homePathFor } from '../../lib/auth/roles';
	import { clearSession, requireSession } from '../../lib/auth/session';
	import StudentShell from '../../lib/components/StudentShell.svelte';
	import { setStudentContext, type StudentContext } from '../../lib/student/context';
	import { studentRouteMeta } from '../../lib/student/routes';
	import { redirectOnAuthFailure } from '../../lib/student/session';

	let { children }: LayoutProps = $props();

	const student = $state<StudentContext>({ user: null, token: '' });
	setStudentContext(student);

	let booting = $state(true);
	let bootError = $state('');
	const meta = $derived(studentRouteMeta(page.url.pathname));

	onMount(() => {
		void boot();
	});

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

			student.token = session.token;
			student.user = session.user;
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			bootError = describeError(cause, '无法加载学生工作台，请稍后重试。');
		} finally {
			booting = false;
		}
	}

	async function signOut() {
		clearSession();
		await goto(resolve('/'), { replaceState: true });
	}
</script>

{#if booting}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="flex items-center gap-3 text-sm">
			<span
				class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
				aria-hidden="true"
			></span>
			正在加载学生工作台…
		</p>
	</main>
{:else if bootError}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6">
		<div class="w-full max-w-md rounded-3xl border border-line bg-surface p-7">
			<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">
				Student services
			</p>
			<h1 class="mt-2 text-xl font-semibold text-foreground">无法加载学生工作台</h1>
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
{:else if student.user}
	<StudentShell user={student.user} active={meta.active} title={meta.title}>
		{@render children()}
	</StudentShell>
{:else}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="flex items-center gap-3 text-sm">
			<span
				class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
				aria-hidden="true"
			></span>
			正在加载学生工作台…
		</p>
	</main>
{/if}
