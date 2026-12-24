<script lang="ts">
	import { resolve } from '$app/paths';

	let {
		href = '/'
	}: { href?: '/' | '/(student)/dashboard' | '/teacher' | '/counselor' | '/admin/people' } =
		$props();
</script>

<a
	href={resolve(href)}
	class="inline-flex items-center gap-3 rounded-2xl pr-3 transition-opacity hover:opacity-90 focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:ring-offset-2 focus-visible:ring-offset-midnight focus-visible:outline-none"
>
	<span
		class="flex h-11 w-11 shrink-0 items-center justify-center rounded-2xl border border-line bg-surface"
		aria-hidden="true"
	>
		<img src="/app-icon.png" alt="" width="36" height="36" class="h-9 w-9" />
	</span>
	<span class="flex flex-col">
		<span class="text-sm font-semibold tracking-[0.22em] text-foreground">SCS</span>
		<span class="text-[10px] font-medium tracking-[0.18em] text-muted uppercase">
			Student Course System
		</span>
	</span>
</a>
