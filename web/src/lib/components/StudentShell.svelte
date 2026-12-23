<script lang="ts">
	import type { Snippet } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import type { Profile } from '../api/auth';
	import { ROLE_LABELS } from '../auth/roles';
	import { clearSession } from '../auth/session';
	import BrandMark from './BrandMark.svelte';
	import DashboardIcon from './DashboardIcon.svelte';
	import StudentNav from './StudentNav.svelte';

	let {
		user,
		active,
		title,
		children
	}: {
		user: Profile;
		active: 'dashboard' | 'enroll' | 'evaluations' | 'contact';
		title: string;
		children: Snippet;
	} = $props();

	const sections = [
		{ label: '本周课表', anchor: 'schedule' },
		{ label: '成绩记录', anchor: 'grades' },
		{ label: '学业进度', anchor: 'progress' },
		{ label: '待办事项', anchor: 'tasks' }
	] as const;

	const services = [
		{
			key: 'enroll',
			label: '选课与退课',
			href: '/(student)/student/enroll',
			icon: 'book'
		},
		{
			key: 'evaluations',
			label: '课程评价',
			href: '/(student)/student/evaluations',
			icon: 'award'
		},
		{
			key: 'contact',
			label: '联系方式',
			href: '/(student)/student/contact',
			icon: 'user'
		}
	] as const;

	function navLinkClass(selected: boolean): string {
		return selected
			? 'flex items-center gap-3 rounded-xl bg-accent/10 px-3 py-2.5 text-sm font-medium text-accent focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none'
			: 'flex items-center gap-3 rounded-xl px-3 py-2.5 text-sm font-medium text-muted transition-colors hover:bg-midnight/60 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none';
	}

	const subNavLinkClass =
		'flex items-center rounded-lg px-2.5 py-1.5 text-xs font-medium text-muted transition-colors hover:bg-midnight/60 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none';

	async function signOut() {
		clearSession();
		await goto(resolve('/'), { replaceState: true });
	}
</script>

<div class="relative min-h-screen bg-midnight text-foreground">
	<div class="page-aura pointer-events-none absolute inset-0" aria-hidden="true"></div>
	<div class="page-grid pointer-events-none absolute inset-0" aria-hidden="true"></div>

	<div class="relative z-10 mx-auto flex min-h-screen w-full max-w-[1600px]">
		<aside
			aria-label="工作台侧边栏"
			class="hidden w-[272px] shrink-0 flex-col border-r border-line/70 bg-surface px-4 py-5 lg:sticky lg:top-0 lg:flex lg:h-screen lg:overflow-y-auto"
		>
			<BrandMark href="/(student)/dashboard" />

			<nav class="mt-8 flex flex-1 flex-col gap-1" aria-label="工作台导航">
				<p class="mb-2 px-3 text-[10px] font-semibold tracking-[0.2em] text-muted/70 uppercase">
					学生服务
				</p>
				<a
					href={resolve('/(student)/dashboard')}
					aria-current={active === 'dashboard' ? 'page' : undefined}
					class={navLinkClass(active === 'dashboard')}
				>
					<DashboardIcon name="home" class="h-[18px] w-[18px]" />
					工作台
				</a>
				{#if active === 'dashboard'}
					<div
						role="group"
						aria-label="工作台子导航"
						class="my-1 ml-5 flex flex-col gap-0.5 border-l border-line/60 pl-3"
					>
						{#each sections as link (link.label)}
							<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
							<a href={`${resolve('/(student)/dashboard')}#${link.anchor}`} class={subNavLinkClass}>
								{link.label}
							</a>
						{/each}
					</div>
				{/if}
				{#each services as service (service.key)}
					<a
						href={resolve(service.href)}
						aria-current={active === service.key ? 'page' : undefined}
						class={navLinkClass(active === service.key)}
					>
						<DashboardIcon name={service.icon} class="h-[18px] w-[18px]" />
						{service.label}
					</a>
				{/each}

				<div class="my-3 border-t border-line/60"></div>
				<a href={resolve('/status')} class={navLinkClass(false)}>
					<DashboardIcon name="status" class="h-[18px] w-[18px]" />
					系统状态
				</a>
			</nav>
		</aside>

		<div class="flex min-w-0 flex-1 flex-col">
			<header class="sticky top-0 z-30 border-b border-line/60 bg-midnight px-4 sm:px-8 lg:px-10">
				<div class="flex min-h-16 flex-wrap items-center justify-between gap-x-4 gap-y-2 py-2">
					<div class="flex min-w-0 items-center gap-3">
						<div class="lg:hidden">
							<BrandMark href="/(student)/dashboard" />
						</div>
						<div class="hidden items-center gap-2 text-sm lg:flex">
							<span class="text-muted">SCS</span>
							<span class="text-muted/40">/</span>
							<span class="font-medium text-foreground">{title}</span>
						</div>
					</div>

					<div class="flex flex-wrap items-center justify-end gap-2 sm:gap-3">
						<a
							href={resolve('/change-password')}
							class="hidden rounded-lg px-2.5 py-1.5 text-xs font-medium text-muted transition-colors hover:bg-surface hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none sm:inline-flex"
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
							<span class="hidden min-w-0 leading-tight sm:block">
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

			<div class="border-b border-line/60 px-4 py-3 sm:px-8 lg:hidden">
				<StudentNav {active} />
			</div>

			<main class="flex-1 px-5 pt-6 pb-10 sm:px-8 lg:px-10 lg:pt-8 lg:pb-12">
				<div class="mx-auto w-full max-w-[1320px]">
					{@render children()}
				</div>
			</main>
		</div>
	</div>
</div>
