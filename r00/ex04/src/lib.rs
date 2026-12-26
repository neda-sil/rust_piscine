/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   lib.rs                                             :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: neda-sil <neda-sil@student.42.fr>          +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/26 22:25:19 by neda-sil          #+#    #+#             */
/*   Updated: 2026/12/26 22:58:30 by neda-sil         ###   ########.fr       */
/*                                                                            */
/* ************************************************************************** */

pub fn ft_fibonacci(n: u32) -> Option<u64>
{
	let mut res: u128 = 0;
	let mut curr: u128 = 1;
	let mut prev: u128 = 0;

	if n == 0
	{
		return Some(0);
	}
	if n == 1
	{
		return Some(1);
	}
	for _ in 1..n
	{
		res = curr + prev;
		prev = curr;
		curr = res;
		if res > u64::MAX as u128
		{
			return None;
		}
	}
	return Some(res as u64);
}
