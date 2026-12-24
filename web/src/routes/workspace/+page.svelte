<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { homePathFor } from '../../lib/auth/roles';
	import { requireSession } from '../../lib/auth/session';

	onMount(() => {
		void redirect();
	});

	async function redirect() {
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
			await goto(resolve(homePathFor(session.user.kind)), { replaceState: true });
		} catch {
			await goto(resolve('/'), { replaceState: true });
		}
	}
</script>

<svelte:head>
	<title>跳转中 · SCS Student Course System</title>
</svelte:head>

<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
	<p role="status" class="flex items-center gap-3 text-sm">
		<span
			class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
			aria-hidden="true"
		></span>
		正在进入工作台…
	</p>
</main>
