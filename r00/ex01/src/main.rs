/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   main.rs                                            :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: neda-sil <neda-sil@student.42.fr>          +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/25 17:40:34 by neda-sil          #+#    #+#             */
/*   Updated: 2026/12/25 18:08:26 by neda-sil         ###   ########.fr       */
/*                                                                            */
/* ************************************************************************** */

/*
	In this exercise, we have to make a loop to print numbers followed by a new line.
	The twist is to print "Fizz", "Buzz" or "FizzBuzz" if it's a multiple of 3, 5 or both.

	"let" : define a variable
	"mut" : to say that it's mutable
	I finally didn't use it, but it's there and now i know
	
	"for" loop works like this :
	for               i               in               1..101
	name of the      var           using this       first to last
	loop                             range          in this range

	if you want to say "from 1 to 100", you can do "1..=100"
	if you want to say "from 100 to 1", you have to do "(1..101).rev"

	to print a var with "println!" you have to add "{}" and put the var name
	adding a comma after the string
*/

fn main()
{
	// let mut	x = 1;
	for i in 1..101
	{
		if i % 3 == 0
		{
			if i % 5 == 0
			{
				println!("FizzBuzz");
			}
			else
			{
				println!("Fizz");
			}
		}
		if i % 5 == 0
		{
			println!("Buzz");
		}
		else
		{
			println!("{}", i);
		}
	}
}