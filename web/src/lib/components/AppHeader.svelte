<script lang="ts">
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import type { Profile } from '../api/auth';
	import { ROLE_LABELS } from '../auth/roles';
	import { clearSession } from '../auth/session';
	import BrandMark from './BrandMark.svelte';
	import DashboardIcon from './DashboardIcon.svelte';

	let {
		user,
		homeHref = '/'
	}: {
		user: Profile;
		homeHref?: '/' | '/(student)/dashboard' | '/admin/people' | '/workspace';
	} = $props();

	async function signOut() {
		clearSession();
		await goto(resolve('/'), { replaceState: true });
	}
</script>

<header class="shrink-0 border-b border-line/60 bg-midnight/90 backdrop-blur">
	<div
		class="mx-auto flex min-h-16 w-full max-w-[1320px] flex-wrap items-center justify-between gap-3 px-5 py-3 sm:px-8 lg:px-10"
	>
		<BrandMark href={homeHref} />

		<div class="flex flex-wrap items-center justify-end gap-2 sm:gap-3">
			<a
				href={resolve('/status')}
				class="rounded-lg px-2.5 py-1.5 text-xs font-medium text-muted transition-colors hover:bg-surface hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
			>
				系统状态
			</a>
			<a
				href={resolve('/change-password')}
				class="rounded-lg px-2.5 py-1.5 text-xs font-medium text-muted transition-colors hover:bg-surface hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
			>
				修改密码
			</a>
			<span class="hidden h-6 w-px bg-line/70 sm:block" aria-hidden="true"></span>
			<span class="flex min-w-0 items-center gap-2">
				<span
					class="flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-primary/30 text-xs font-semibold text-foreground"
					aria-hidden="true"
				>
					{user.full_name.slice(0, 1)}
				</span>
				<span class="min-w-0 leading-tight">
					<span class="block max-w-32 truncate text-xs font-medium text-foreground">
						{user.full_name}
					</span>
					<span class="block text-[10px] text-muted">
						{ROLE_LABELS[user.kind]} · {user.uid}
					</span>
				</span>
			</span>
			<button
				type="button"
				onclick={signOut}
				class="inline-flex items-center gap-1.5 rounded-lg border border-line/70 px-2.5 py-1.5 text-xs font-medium text-muted transition-colors hover:border-accent/40 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none"
			>
				<DashboardIcon name="logout" class="h-3.5 w-3.5" />
				退出登录
			</button>
		</div>
	</div>
</header>
