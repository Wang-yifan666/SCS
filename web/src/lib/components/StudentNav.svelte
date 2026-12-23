<script lang="ts">
	import { resolve } from '$app/paths';

	let {
		active
	}: {
		active: 'dashboard' | 'enroll' | 'evaluations' | 'contact';
	} = $props();

	const links = [
		{ key: 'dashboard', label: '工作台', href: '/(student)/dashboard' },
		{ key: 'enroll', label: '选课与退课', href: '/(student)/student/enroll' },
		{ key: 'evaluations', label: '课程评价', href: '/(student)/student/evaluations' },
		{ key: 'contact', label: '联系方式', href: '/(student)/student/contact' },
		{ key: 'status', label: '系统状态', href: '/status' }
	] as const;
</script>

<nav
	aria-label="学生服务导航"
	class="flex flex-wrap items-center gap-1 rounded-2xl border border-line/70 bg-surface/80 p-1.5"
>
	{#each links as link (link.key)}
		<a
			href={resolve(link.href)}
			aria-current={active === link.key ? 'page' : undefined}
			class="rounded-xl px-3.5 py-2 text-xs font-medium transition-colors focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none {active ===
			link.key
				? 'bg-accent/15 text-accent'
				: 'text-muted hover:bg-midnight/60 hover:text-foreground'}"
		>
			{link.label}
		</a>
	{/each}
</nav>
