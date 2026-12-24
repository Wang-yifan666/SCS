<script lang="ts">
	import type { Snippet } from 'svelte';
	import { resolve } from '$app/paths';
	import type { Profile } from '../api/auth';
	import { homePathFor } from '../auth/roles';
	import AppHeader from './AppHeader.svelte';

	type StaffActive =
		'teacher' | 'counselor' | 'people' | 'academics' | 'scheduling' | 'rights' | 'reports';

	let {
		user,
		active,
		children
	}: {
		user: Profile;
		active: StaffActive;
		children: Snippet;
	} = $props();

	const links = [
		{ key: 'teacher', label: '教学工作台' },
		{ key: 'counselor', label: '辅导员工作台' },
		{ key: 'people', label: '人员管理' },
		{ key: 'academics', label: '基础数据' },
		{ key: 'scheduling', label: '排课管理' },
		{ key: 'rights', label: '权限管理' },
		{ key: 'reports', label: '报表中心' }
	] as const;

	function hrefFor(key: StaffActive): string {
		switch (key) {
			case 'teacher':
				return resolve('/teacher');
			case 'counselor':
				return resolve('/counselor');
			case 'people':
				return resolve('/admin/people');
			case 'academics':
				return resolve('/admin/academics');
			case 'scheduling':
				return resolve('/admin/scheduling');
			case 'rights':
				return resolve('/admin/rights');
			case 'reports':
				return resolve('/admin/reports');
		}
	}

	const visibleLinks = $derived(
		links.filter((link) => {
			if (link.key === 'teacher') return user.kind === 'TEA';
			if (link.key === 'counselor') return user.kind === 'ADV';
			return user.kind === 'ADM';
		})
	);
</script>

<!-- eslint-disable svelte/no-navigation-without-resolve -->
<div class="min-h-screen bg-midnight text-foreground">
	<div class="page-aura pointer-events-none fixed inset-0" aria-hidden="true"></div>
	<div class="page-grid pointer-events-none fixed inset-0" aria-hidden="true"></div>

	<div class="relative z-10 min-h-screen">
		<AppHeader {user} homeHref={homePathFor(user.kind)} />

		<nav
			aria-label="角色工作台导航"
			class="border-b border-line/60 bg-midnight/80 px-5 sm:px-8 lg:px-10"
		>
			<div class="mx-auto flex w-full max-w-[1320px] flex-wrap items-center gap-1 py-2">
				{#each visibleLinks as link (link.key)}
					<a
						href={hrefFor(link.key)}
						aria-current={active === link.key ? 'page' : undefined}
						class="rounded-lg px-3 py-2 text-xs font-medium transition-colors focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none {active ===
						link.key
							? 'bg-accent/15 text-accent'
							: 'text-muted hover:bg-surface hover:text-foreground'}"
					>
						{link.label}
					</a>
				{/each}
			</div>
		</nav>

		<main class="mx-auto w-full max-w-[1320px] px-5 py-7 sm:px-8 lg:py-10">
			{@render children()}
		</main>
	</div>
</div>
