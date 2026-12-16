Introduction to Dynamic Programming

  A beginner-friendly lecture on how to stop solving the same subproblem a hundred times and learn to recognize dynamic programming problems.

------------------------------------------------------------------------

Contents

1.  Why use dynamic programming?
2.  Warm-up: Fibonacci numbers
3.  Memoization: recursion that remembers
4.  Tabulation (the iterative method)
5.  Saving memory
6.  The grasshopper problem: states and transitions
7.  Generalization: jumps of up to k cells and a sliding sum
8.  From counting ways to minimizing cost
9.  Reconstructing the answer: the cost and the path
10. A general framework for solving DP problems
11. Matrix exponentiation (advanced bonus)
12. Cheat sheet: classic DP problems
13. Practice: four Codeforces problems with full walkthroughs
14. Summary and what to learn next

------------------------------------------------------------------------

1. Why use dynamic programming?

Imagine that you need to calculate something, and the solution to the problem naturally reduces to solving exactly the same, but simpler problem. For example, to calculate the 10th Fibonacci number, you need to know the 9th and 8th. To count the 9th, you need to know the 8th and 7th. And so on.

If you solve this head-on through recursion (the function calls itself), an unpleasant thing happens: the same subtasks are solved again many times. Dynamic programming (DP) is a set of techniques that allow you to avoid this: calculate each subtask once, remember the result and reuse it.

The formula is simple:

  The essence of DP is not to count the same thing twice.

It sounds banal, but it is on this idea that the solution to a huge number of programming problems is built - from simple to very complex.

Terms that will be encountered next: - State is a “snapshot” of a subtask that uniquely describes it. For example, “what Fibonacci number are we counting” is a state defined by a single number n. - Transition is a rule for how to obtain the value of another from the values of one state. For example, F(n) = F(n-1) + F(n-2) is a transition. - Base (base case) - states whose values are known immediately, without calculations (for example, F(0) = 0, F(1) = 1).

------------------------------------------------------------------------

2. Warm-up: Fibonacci numbers

Classic definition of the Fibonacci sequence:

F(0) = 0,  F(1) = 1,  F(n) = F(n − 1) + F(n − 2) for n ≥ 2

This is literally written using a recursive function in C++:

    int f(int n) {
        if (n == 0) return 0;
        if (n == 1) return 1;
        return f(n - 1) + f(n - 2);
    }

It looks innocent, but let's see what happens inside when you call f(5). Function f(5) calls f(4) and f(3). But f(4) also calls f(3) (again!) and f(2). That is, f(3) will be calculated again, although we have already counted it inside the call f(4). ![[Pasted image 20260712164451.png]]

If you draw a tree of all calls, it turns out that it is very “branchy”: the number of calls grows exponentially, approximately like O(2^(n)) (the O(⋅) icon is the “growth order”, that is, how quickly the program’s running time grows as n increases; the smaller the degree or base inside the brackets, the faster the program runs).

To get a feel for the scale: f(29) is already more than million function calls. And f(40) on a regular computer will take much longer to count than a second. At the same time, we only have n + 1 real, different subtasks (numbers from F(0) to F(n)). Almost all of this work is a re-counting of what has already been calculated.

------------------------------------------------------------------------

3. Memoization: recursion that remembers

The idea is very simple: before counting f(n), let's look in the "notebook" (in English memo - hence the word memoization, not to be confused with the word "memorization" - this is exactly "writing in a notebook", memoization). If there is already an answer there, we’ll just return it. If not, we will count as usual, and we will definitely write the result in a notebook before returning it.

    const int MAXN = 100;
    bool found[MAXN]; // found[n] == true if f(n) has already been calculated
    int memo[MAXN];   // memo[n] stores the calculated value

    int f(int n) {
        if (found[n]) return memo[n];   // already computed; return the cached result
        if (n == 0) return 0;
        if (n == 1) return 1;

        found[n] = true;
        return memo[n] = f(n - 1) + f(n - 2); // compute and cache the result
    }

What's going on here: - found[MAXN] is an array of Boolean flags (“counted / not counted”). By default, for global arrays in C++, all elements are equal to false - this is convenient, you don’t need to initialize anything again. - memo[MAXN] is an array where the result of f(n) is stored directly for each n. - The line return memo[n] = f(n - 1) + f(n - 2); does two things at once: it stores the result in memo[n] and returns it (in C++, the assignment operator = is itself an expression and returns the assigned value).

The result is impressive: the f(29), which previously required more than a million calls, now requires only 57 calls - approximately 20,000 times less! And note: now the bottleneck is not speed, but overflow of the type int - f(46) - the last Fibonacci number, which still fits into the 32-bit signed int.

This approach is called top-down (“top-down”): we access the function with the n we are interested in “from above”, and the calculation goes down to the base cases, cutting corners along the way thanks to memoization.

Where else can you store a notebook if the state is not just a number, but, for example, a string or a pair of numbers? Then map (balanced search tree) or unordered_map (hash table) will do:

    unordered_map<int, int> memo;
    int f(int n) {
        if (memo.count(n)) return memo[n]; // count() - is there such a key?
        if (n == 0) return 0;
        if (n == 1) return 1;
        return memo[n] = f(n - 1) + f(n - 2);
    }

memo.count(n) returns 1 if the key n is already in the container, and 0 if not (for map/unordered_map the keys are unique, so count can only be 0 or 1). An array is almost always faster (access via O(1) without overhead), but map/unordered_map are indispensable when the state does not fit into a simple array index.

How to estimate the operating time of a memoized solution (in simple terms, “on your fingers”):

opening hours ≈ work on one subtask × number of different subtasks

For Fibonacci with an array: subtasks O(n), work for each - O(1), total O(n).

------------------------------------------------------------------------

4. Tabulation (the iterative method)

Memoization has an alternative - bottom-up (“bottom-up”). Instead of recursively descending from n to the base cases, we start immediately from the base cases and fill the table (array) forward until we get to the desired n.

    const int MAXN = 100;
    int fib[MAXN];

    int f(int n) {
        fib[0] = 0;
        fib[1] = 1;
        for (int i = 2; i <= n; i++)
            fib[i] = fib[i - 1] + fib[i - 2];

        return fib[n];
    }

No recursion, no function calls to itself - a regular loop for. This is often faster (no overhead of function calls) and more reliable (there are no stack overflows with large n, which can be a concern with deep recursion).

The general idea of bottom-up: count the states in such an order that by the time the state is calculated, all the states on which it depends have already been counted. For Fibonacci it’s simple - we go from left to right, from 0 to n.

------------------------------------------------------------------------

5. Saving memory

Note that to calculate fib[i], we actually only need the last two values - fib[i-1] and fib[i-2]. Storing the entire array of size n is wasteful. You can get by with an array of a fixed size (independent of n) of 3 cells, using the remainder of the division:

    const int MAX_SAVE = 3;
    int fib[MAX_SAVE];

    int f(int n) {
        fib[0] = 0;
        fib[1] = 1;
        for (int i = 2; i <= n; i++)
            fib[i % MAX_SAVE] = fib[(i - 1) % MAX_SAVE] + fib[(i - 2) % MAX_SAVE];

        return fib[n % MAX_SAVE];
    }

i % MAX_SAVE is the remainder of dividing i by 3, that is, the values are repeated cyclically: 0, 1, 2, 0, 1, 2, 0, 1, 2, ... We seem to be “overwriting” the oldest of the three stored numbers with the new one, because we will no longer need it. Previously the memory was O(n) (an array of size n), now it is O(1) (three cells, no matter how large n is).

This is a very common technique in DP: if the transition does not require the entire array, but only the “tail” of the last few values, keep only this tail in memory.

Total, this is the whole essence of dynamic programming: do not recalculate what has already been calculated. Everything else is variations on this theme. Next, we will learn to recognize states and transitions in problems that look more complex than Fibonacci.

------------------------------------------------------------------------

6. The grasshopper problem: states and transitions

Classic learning problem (sometimes called the “kangaroo problem” or “frog problem” - the essence is the same):

  There is a grasshopper on a strip of n cells. In one jump he can move 1 or 2 cells forward. How many different ways are there to get from cell 1 to cell n?

How to find the transition. Let's ask ourselves: what could be the last jump for the grasshopper to end up in cell i? Either he jumped from cell i-1 (1 square) or from cell i-2 (2 squares). There are no other options. This means that the number of ways to get to i is equal to the sum of the number of ways to get to i-1 and to i-2:

ways[i] = ways[i − 1] + ways[i − 2]

This is exactly the Fibonacci recurrence relation! Only the basic cases are slightly different: ways[1] = 1 (there is already a grasshopper in the starting cell - one way, “don’t jump anywhere”), ways[2] = 1 (jump immediately 2 forward).

    vector<long long> ways(n + 1);
    ways[1] = 1;
    if (n >= 2) ways[2] = 1;
    for (int i = 3; i <= n; i++)
        ways[i] = ways[i - 1] + ways[i - 2];

What is important here is not so much the solution itself (it really coincides with Fibonacci), but rather the way of thinking: we set a state (“the grasshopper is in the cell i”) and found the transition—from which previous states one can get to the current one. This is a universal recipe for DP, which will work in tasks that are much more complex.

------------------------------------------------------------------------

7. Generalization: jumps of up to k cells and a sliding sum

Let's complicate the task:

  The grasshopper can now jump not 1-2, but any number of cells from 1 to k. How many ways to get to cell n?

We reason in a similar way: the last jump could have been 1, 2, ..., or k cells back. This means:

$$ways[i] = ways[i-1] + ways[i-2] + \dots + ways[i-k] = \sum_{j=1}^{k} ways[i-j]$$

In general, this counts as O(k) operations for each i cell, for a total of O(nk) for the entire task - with large k it can be slow.

Optimization - sliding window sum. Note that the sum ways[i-1] + ... + ways[i-k] differs from the previous sum ways[i-2] + ... + ways[i-k-1] by only two terms: we add the new ways[i-1] and remove the obsolete ways[i-k-1], which “fell out” of the window of size k. This means that you can store the current amount in a separate variable and update it with O(1) at each step, instead of recalculating the entire amount again:

    vector<long long> ways(n + 1, 0);
    ways[0] = 1; // way to “stand still” - auxiliary base
    long long window = 0; // sum ways[i-1..i-k]

    for (int i = 1; i <= n; i++) {
        window += ways[i - 1];               // added a new value to the left
        if (i - k - 1 >= 0) window -= ways[i - k - 1]; // removed what fell out of the window
        ways[i] = window;
    }

This is a standard trick - sliding window on top of prefix sums. It turns O(nk) into O(n) and is often found where the transition "sums over a segment of previous states."

------------------------------------------------------------------------

8. From counting ways to minimizing cost

So far we have been counting number of ways. But more often in problems you need to find the optimal (minimum or maximum) value. Let's modify the grasshopper problem:

  Each i square has a cost cost[i] (for example, how much damage does a grasshopper take if it steps on it). The grasshopper jumps 1 or 2 squares forward as before. Find the minimum total cost of the path from cell 1 to cell n (the cost of the starting cell is also taken into account).

Only the “combination operation” of transitions changes: instead of the sum of the methods, we take the minimum of the previous states plus the cost of the current cell:

minCost[i] = cost[i] + min (minCost[i − 1], minCost[i − 2])

    vector<long long> minCost(n + 1);
    minCost[1] = cost[1];
    minCost[2] = cost[2] + min(minCost[1], (long long)cost[2] /* if the jump is immediately on 2 without intermediate */);
    // in practice, cell 2 usually only has access to a path through cell 1,
    // therefore, the basic cases need to be thought out for the specific conditions of the problem
    for (int i = 3; i <= n; i++)
        minCost[i] = cost[i] + min(minCost[i - 1], minCost[i - 2]);

Please note: the structure of the solution has not changed, only the operation has changed ("sum" → "minimum"). This is very typical for DP: once you have found the right states and transitions, then it’s a question of what exactly you want to get (number of ways, minimum cost, maximum cost, does the path even exist, etc.).

min(a, b) - standard function from the <algorithm> header file (usually accessible through <bits/stdc++.h>), returns the smaller of two values. Similarly, there is max(a, b), as well as versions min({a, b, c}) / max({a, b, c}), which accept an initialization list (std::initializer_list) of an arbitrary number of values - convenient when there are more than two transitions.

------------------------------------------------------------------------

9. Reconstructing the answer: the cost and the path

Sometimes it is not enough to find the minimum cost - you also need to derive the path that led to it. To do this, when calculating minCost[i], we additionally remember “where” we came from - from i-1 or from i-2:

    vector<long long> minCost(n + 1);
    vector<int> prev(n + 1); // prev[i] — from which cell they came to cell i

    for (int i = 3; i <= n; i++) {
        if (minCost[i - 1] < minCost[i - 2]) {
            minCost[i] = cost[i] + minCost[i - 1];
            prev[i] = i - 1;
        } else {
            minCost[i] = cost[i] + minCost[i - 2];
            prev[i] = i - 2;
        }
    }

    // restoring the path from the end
    vector<int> path;
    for (int cur = n; cur != 0; cur = prev[cur])
        path.push_back(cur);
    reverse(path.begin(), path.end()); // the path was assembled backwards, we turn it around

reverse(begin, end) (from <algorithm>) expands the container elements in the range [begin, end) in place - a very common function when restoring answers in DP, since the path is almost always easier to assemble from the end to the beginning (we know “where we came from” to the current state, and not “where we will go” from it).

General technique: create a separate “ancestor” array (prev/parent) of the same dimension as the main DP array. Fill it at the same time as the main array. At the end, follow it from the answer back to the start.

------------------------------------------------------------------------

10. A general framework for solving DP problems

Let’s put everything that has been said into a single recipe that can be applied to almost any DP task:

1.  Define the state. What uniquely describes the subtask? Often this is a single index (i), but there may be a pair of indices (for example, "the first i characters of string A and the first j characters of string B" - as in the longest common subsequence problem), a bit mask, a busy/free state, and so on.
2.  Define the transition. How is the value of the current state expressed in terms of the values of other states? There are usually two ways to think about transitions:
    - By incoming edges (“Where could I get here from?”) — we go through all the “ancestors” of the current state. This is what we did with the grasshopper: ways[i] = ways[i-1] + ways[i-2].
    - Along outgoing edges (“Where can I go from here?”) — we go through all the states that can be reached from the current one, and add our contribution “in advance” to them. This is convenient when it is difficult to list “backward” transitions, but easy to list “forward” transitions.

    Example on outgoing edges: let it be possible to go from the state i to the state i - d for any divisor d of the number i (that is, the steps are irregular and it is easier to list them “starting from a point” rather than “arriving at a point”, since searching for all numbers for which i - x is a divisor of x was would be inconvenient). Then it is more natural to go along i from larger to smaller and distribute the contribution of the i state to all valid i - d, rather than try to collect it “incoming”.
3.  Choose the order of traversing states in which by the time the state is calculated, all the “previous” states it needs are already ready. Most often it is simply “from left to right” by index, but not always - sometimes it is more convenient in descending order, sometimes along diagonals (in problems on two lines), sometimes through explicit recursion with memoization, if the order is not topologically obvious.
4.  Define base cases - states that are evaluated without transitions.
5.  Implement - top-down (recursion + memory of what was calculated) or bottom-up (table + loops). The first is usually easier to write and there is less risk of making a mistake with the traversal order, the second is usually faster and is not afraid of stack overflow.
6.  If necessary, optimize memory (if the transition requires not the entire array, but the last few values, store only them) and restore the path (via the ancestor array) if the task asks not only a number, but also the answer itself (sequence of actions).

Keep this checklist at hand when you encounter a new task - 90% of the work in DP is precisely steps 1 and 2, then almost always mechanics.

------------------------------------------------------------------------

11. Matrix exponentiation (advanced bonus)

You can skip this section on your first read - it is not required for solving the problems below, but is useful if you need to calculate the Fibonacci number (or similar linear recurrence) for a huge n, for example, n = 10^18.

The transition (F_i, F_{i+1}) \to (F_{i+1}, F_{i+2}) can be written as multiplication of a vector by a matrix:

$$\begin{pmatrix} F_{i+1} \\ F_{i+2} \end{pmatrix}
=
\begin{pmatrix} 0 & 1 \\ 1 & 1 \end{pmatrix}
\begin{pmatrix} F_i \\ F_{i+1} \end{pmatrix}$$

Then, to get F_(n), it is enough to raise the matrix $\begin{pmatrix} 0&1\\1&1\end{pmatrix}$ to the power n − 1 and multiply by the base vector (F₁, F₂). And raising a matrix to a power can be done in O(log n) multiplications using fast exponentiation (binary exponentiation - we decompose the exponent into bits, like a binary number, and sequentially square it).

The resulting complexity is O(log n) matrix multiplications, but each 2 × 2 matrix multiplication costs O(2³) = O(8) operations (in general, a m matrix multiplication costs O(m³)), so there is overhead. This technique is especially useful when calculating modulo a large prime number, when n is too large for a regular loop.

This is already beyond the scope of the "introduction", but it is useful to know that such a tool exists - when faced with the problem "calculate the linear recurrence for n up to 10^18 modulo" you will know where to look.

------------------------------------------------------------------------

12. Cheat sheet: classic DP problems

Studying these “name” problems is a great way to improve your ability to recognize DP patterns. It is recommended to go through them all at least once when you feel more confident.

  -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
  Title                                            The essence of the problem
  ------------------------------------------------ ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
  0–1 Knapsack                                     Given N items with weights w_i and values v_i, maximum weight W. Maximize the total value of the selected items so that the total weight does not exceed W (we either take each item in its entirety or not take it at all).

  Subset Sum                                       Given N numbers and number T. Determine whether there is a subset of numbers with sum exactly T.

  Longest Increasing Subsequence (LIS)             Given an array of N numbers. Find the length of the longest subsequence in which each next element is strictly greater than the previous one.

  Counting paths in the table                      Given are N and M. Count the number of different paths from cell (1,1) to cell (N,M), if you are allowed to walk only to the right or down.

  Longest Common Subsequence (LCS)                 The strings s and t are given. Find the length of the longest string that is a subsequence of both s and t.

  Longest path in a directed acyclic graph (DAG)   Find the longest path in a graph without cycles.

  Longest Palindromic Subsequence (LPS)            Find the length of the longest subsequence of a string that reads the same in both directions.

  Rod Cutting                                      A rod of length n must be cut at specified points; the cost of one cut is equal to the length of the piece being cut. Minimize the total cost of all cuts.

  Edit Distance                                    The minimum number of operations (insertion, deletion, character replacement) to turn one string into another.
  -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------

More advanced topics that you should move on to after mastering the basics: - DP by bit masks (bitmask DP / profile DP) - the state encodes a subset through the bits of a number. - Digit DP — counting numbers with specified properties in the range [L, R], where the state is the “digit position” plus additional flags. - Tree DP - the state is tied to the top of the tree, transitions go from children to parent (or vice versa).

------------------------------------------------------------------------

13. Practice: four Codeforces problems with full walkthroughs

How to use this section: First try to solve the problem yourself (follow the link, read the Codeforces condition, try to write the code and submit). Once you decide—or if you get stuck—check out the breakdown below. Each analysis contains a theory, an idea for an algorithm, C++ code and line-by-line explanations of the functions used.

The tasks are arranged in increasing difficulty.

------------------------------------------------------------------------

Problem 1. Cut Ribbon (Codeforces 189A)

Link: https://codeforces.com/problemset/problem/189/A

Condition (briefly): given a ribbon of length n and three numbers a, b, c. The tape must be cut into pieces, each of which has the length exactly a, b or c (you can use as many pieces of each type as you like, including zero). All tape must be used without any residue. You need to maximize the number of pieces. It is guaranteed that at least one way to cut the tape exists.

Theoretical basis. This is a direct generalization of the problem about the grasshopper from section 7 - only there the grasshopper could “jump” to 1..k cells, and here we can “cut off” a piece of length a, b or c. Essentially, the task is to find how many “jumps” of a fixed length a, b, c can accurately “jump” to the n mark, maximizing the number of jumps.

Algorithm idea. Let's create an array dp of length n + 1, where dp[i] is the maximum number of pieces into which a tape of length i can be cut (or “unattainable” if it cannot be cut this way). Base case: dp[0] = 0 - a tape of zero length can be “cut” into 0 pieces, this is the correct state (used as a base for transitions).

Transition: To obtain a piece of length i, the last piece cut could have been length a, b or c. This means that if earlier (before the last cut) the remainder of the tape was of length i - a, i - b or i - c - and it was achievable - then:

dp[i] = 1 + max (dp[i − a], dp[i − b], dp[i − c])

(we take only those options where i - x \ge 0 and dp[i-x] are really achievable).

The answer is dp[n].

Implementation in C++:

    #include <bits/stdc++.h>
    using namespace std;

    int main() {
        int n, a, b, c;
        cin >> n >> a >> b >> c;

        vector<int> dp(n + 1, -1); // -1 means "unreachable"
        dp[0] = 0;

        for (int i = 1; i <= n; i++) {
            if (i - a >= 0 && dp[i - a] != -1)
                dp[i] = max(dp[i], dp[i - a] + 1);
            if (i - b >= 0 && dp[i - b] != -1)
                dp[i] = max(dp[i], dp[i - b] + 1);
            if (i - c >= 0 && dp[i - c] != -1)
                dp[i] = max(dp[i], dp[i - c] + 1);
        }

        cout << dp[n] << endl;
        return 0;
    }

Explanations for the structures used: - vector<int> dp(n + 1, -1) - creates a dynamic array (std::vector from the header <vector>, included in <bits/stdc++.h>) of size n + 1, where all elements are immediately initialized with the value -1. Unlike a regular C-array, vector manages memory itself and can change its size, but what is important to us here is the convenience of initialization with the -1 value in one line. - The value -1 is used as an "unreachable marker" - since the actual number of pieces cannot be negative, -1 is safe to use as a sign of "you can't jump here." - max(dp[i], dp[i - a] + 1) - standard function std::max from <algorithm>, returns the greater of two values. We sequentially “try” three possible transitions (via a, b, c) and leave the best one (the largest number of pieces). - The i - a >= 0 && dp[i - a] != -1 condition simultaneously checks that such a transition does not go beyond the array (we do not take a negative index) and that the i - a state is generally reachable.

Complexity: in time - O(n) (one pass, at each step there is a constant number of operations), in memory - O(n) (array dp).

Check: for n = 5, a = 5, b = 3, c = 2 the answer is 2 (for example, pieces 3 + 2 or 2 + 3). For n = 7, a = 5, b = 5, c = 2 the answer is 2 (5 + 2).

------------------------------------------------------------------------

Problem 2. Boredom (Codeforces 455A)

Link: https://codeforces.com/problemset/problem/455/A

Condition (briefly): given an array of n integers a_1, ..., a_n (values from 1 to 10^5). In one operation, you can select any element with the value x, remove it from the array along with all elements equal to x - 1 and x + 1 (if any), and get x points. The operations are repeated until the array is empty. You need to maximize the total number of points.

Theoretical basis. This is a very well-known DP pattern, often called by analogy with the “House Robber” task: you cannot simultaneously “take” two adjacent numbers (x and x+1, or x and x-1), but you can “take” everything that has the value x, for once (one operation deletes all occurrences of x at once). This means that the question comes down not to individual elements of the array, but to values from 1 to 10^5: for each value v, let’s count how many times it occurs (cnt[v]), and how many points will be given by “taking” all numbers with the value v at once: gain[v] = v * cnt[v].

Next is the classic “don’t take two adjacent” problem: for each value v you need to decide whether to take it or not, provided that you cannot take v and v-1 at the same time.

Algorithm idea. Let dp[v] be the maximum number of points if we consider only values from 1 to v. Then for each v we have a choice: - do not take the value v - then dp[v] = dp[v-1]; - take the value v (receiving gain[v] points) - but then it was impossible to take v-1, so you need to start from dp[v-2]: dp[v] = dp[v-2] + gain[v].

Let's take the best option:

dp[v] = max (dp[v − 1], dp[v − 2] + gain[v])

The answer is dp[V], where V is the maximum possible value (in this problem it is 10^5).

Implementation in C++:

    #include <bits/stdc++.h>
    using namespace std;

    int main() {
        int n;
        cin >> n;

        const int MAXV = 100001; // values from 1 to 100000
        vector<long long> cnt(MAXV, 0);
        for (int i = 0; i < n; i++) {
            int x;
            cin >> x;
            cnt[x]++;
        }

        vector<long long> gain(MAXV, 0);
        for (int v = 1; v < MAXV; v++)
            gain[v] = (long long)v * cnt[v];

        vector<long long> dp(MAXV, 0);
        dp[1] = gain[1];
        for (int v = 2; v < MAXV; v++)
            dp[v] = max(dp[v - 1], dp[v - 2] + gain[v]);

        cout << dp[MAXV - 1] << endl;
        return 0;
    }

Explanations for the structures used: - vector<long long> cnt(MAXV, 0) - counter array: cnt[v] stores how many times the value v occurred in the input array. The long long type (64-bit integer) is taken with a reserve, since the total response can be large (up to 10^5 * 10^5 = 10^10, which does not fit into the usual 32-bit int, the range of which is approximately up to 2 * 10^9). - cnt[x]++ — when reading the next number x, we increase its counter by 1. This is a standard method of counting frequencies (“frequency array”). - gain[v] = (long long)v * cnt[v] - an explicit type cast of (long long) before multiplication is necessary so that the v * cnt[v] multiplication is performed in 64-bit arithmetic, and does not overflow in intermediate calculations if both multipliers were treated as int. - The dp[v] = max(dp[v - 1], dp[v - 2] + gain[v]) cycle is the heart of the solution and completely repeats the transition formula described above.

Complexity: time - O(n + V), where V = 10^5 (first we read the array as O(n), then one pass through all possible values as O(V)); memory - O(V).

Check: for the array [1, 2, 3] the answer is 4 (we take the value 1 and the value 3, since they are not adjacent: 1*1 + 3*1 = 4; you cannot take 2 at the same time as 1 or 3). For [1, 2, 1, 3, 2, 2, 2, 2, 3] (example from the condition) the answer is 10.

------------------------------------------------------------------------

Problem 3: Vacations (Codeforces 699C)

Link: https://codeforces.com/problemset/problem/699/C

Condition (briefly): given n vacation days. For each day i the type a_i is set: - 0 - neither the gym nor the contest are available on this day (you can only rest); - 1 - only contest available; - 2 - only the gym is available; - 3 - both contest and gym are available (optional).

You can rest (do nothing) any day without restrictions. But you cannot do the same activity (contest or gym) two days in a row - that is, after a day with a contest, the next day is either rest or gym (but not a contest again), and similarly for the gym. It is required to minimize the number of rest days (days when Vasya does nothing).

Theoretical basis. This is a direct analogue of the problem from section 8-9 (minimizing the path cost + restoring the solution), only instead of the “cost of the cell” we have a “rest penalty”, and the restriction is not on the jump position, but on the type of activity in two neighboring states. This is a classic example of a DP, where the state is not just “what day is it”, but a pair (day, what we did on that day).

Algorithm idea. Let's create dp[i][j], where i is the day number (1..n), and j ∈ {0, 1, 2} is what we did on the day i (0 - rest, 1 - contest, 2 - gym). The dp[i][j] value is the minimum number of rest days among the first i days, provided that the j activity is selected on the i day (and, of course, j is valid for the i day on the a_i schedule).

Transitions: - Rest on day i is always allowed, regardless of a_i, and has no restrictions on the previous day:
dp[i][0] = min (dp[i − 1][0], dp[i − 1][1], dp[i − 1][2]) + 1
 - Contest on day i is valid only if a_i = 1 or a_i = 3. At the same time, there shouldn’t be a contest the day before (two contests in a row are not allowed):
dp[i][1] = min (dp[i − 1][0], dp[i − 1][2])
 - Gym on day i is only acceptable if a_i = 2 or a_i = 3. There should be no gym the day before:
dp[i][2] = min (dp[i − 1][0], dp[i − 1][1])

The base case is the “zero” day before the start of the holidays: we assume that on the eve of the first day we were in all three “states” at the same time with a price of 0 (this is just a convenient technical technique so as not to write out the first day as a separate case - in fact, we are saying “there are no restrictions yet before the start of the holidays”).

The answer is at least dp[n][0], dp[n][1], dp[n][2].

Implementation in C++:

    #include <bits/stdc++.h>
    using namespace std;

    const long long INF = 1e18;

    int main() {
        int n;
        cin >> n;
        vector<int> a(n + 1);
        for (int i = 1; i <= n; i++) cin >> a[i];

        // dp[i] - array of 3 values: [rest, contest, gym]
        vector<array<long long, 3>> dp(n + 1);
        dp[0] = {0, 0, 0}; // base: before the start of the holidays everything is “free” and without restrictions

        for (int i = 1; i <= n; i++) {
            dp[i][0] = min({dp[i - 1][0], dp[i - 1][1], dp[i - 1][2]}) + 1;

            dp[i][1] = INF;
            dp[i][2] = INF;
            if (a[i] == 1 || a[i] == 3)
                dp[i][1] = min(dp[i - 1][0], dp[i - 1][2]);
            if (a[i] == 2 || a[i] == 3)
                dp[i][2] = min(dp[i - 1][0], dp[i - 1][1]);
        }

        cout << min({dp[n][0], dp[n][1], dp[n][2]}) << endl;
        return 0;
    }

Explanations for the structures used: - array<long long, 3> - the std::array container from the <array> header (included in <bits/stdc++.h>), is an array of a fixed size (here - 3 elements) with a convenient {a, b, c} syntax for initialization and the ability to be copied entirely by assignment (dp[0] = {0, 0, 0};), unlike ordinary C-arrays. - min({dp[i-1][0], dp[i-1][1], dp[i-1][2]}) is a version of std::min that accepts an initialization list (std::initializer_list) in curly braces, that is, you can immediately search among at least three (or more) values, and not just two. - const long long INF = 1e18 - used as a "sentinel for infinity" for invalid states (for example, a contest on a day where a_i = 0 or a_i = 2 where a contest is not possible). 1e18 is a long long-compatible large number, guaranteed to be larger than any real answer, but not so large that INF + offset overflows long long (long long maxes out at about 9.2 * 10^18). - The i index goes from 1 to n, and dp[0] is an artificially introduced “zero reference point” that simplifies the code (there is no need to separately process the first day).

Complexity: time - O(n) (each day is processed in a constant number of operations), memory - O(n) (can be reduced to O(1), storing only dp[i-1], similar to the technique from section 5, but with `n$100 this is not necessary).

Bonus - restoration of the schedule. If you need to display not only the number of days of rest, but also the plan itself (what to do on each day), create an additional array choice[i], remembering which j was selected for the minimum in dp[i][0] (similar to the array prev from section 9), and then restore the sequence of actions, going from dp[n][j*] (where j* is the minimum index among the three options on the last day) back to dp[0].

Check: for n = 4, a = [1, 3, 2, 0] the answer is 2.

------------------------------------------------------------------------

Problem 4. Hard problem (Codeforces 706C)

Link: https://codeforces.com/problemset/problem/706/C

Condition (briefly): given a sequence of n words. Each word can either be left as is, or turned over (written backwards) - turning the i word “costs” |w_i| (the length of this word). It is necessary to make sure that the entire sequence of words becomes non-strictly lexicographically non-decreasing (each subsequent word is no less than the previous one when comparing “as in a dictionary”), spending a minimum of the total cost. If this is not possible, display -1.

Theoretical basis. Here the state is not just “which word we are considering”, but a pair (the number of the word, whether it is inverted or not) - that is, each word has exactly two possible “options” (s is the original, 0 is the inversion). This is another example of the “index + additional bit” state, as in the Vacations problem, but instead of three activity options, there are only two: upside down or not.

The idea of the algorithm. Let’s calculate in advance for each word its inverted version. Let's create dp[i][s], where i is the word number (from 0 to n-1), and s ∈ {0, 1} is 0, if the word i is left original, 1, if it is inverted. The value of dp[i][s] is the minimum total cost of reversals for the first i+1 words, provided that the word i is in the s state and the entire sequence up to this point is already non-decreasing.

Base case (first word, index 0): dp[0][0] = 0 (not flipped), dp[0][1] = |w_0| (flipped at a cost of word length).

Transition for the word i (i ≥ 1) and its state s: the word i in the state s can “continue” the sequence after the word i-1 in the state t only if word(i-1, t) \le word(i, s) (the line word(i-1,t) is not lexicographically more than the line word(i,s), where string comparison in C++ is already implemented out of the box as a character-by-character comparison, like in a dictionary). Then:

dp[i][s] = min_(t ∈ {0, 1}, word(i − 1, t) ≤ word(i, s))(dp[i − 1][t] + cost(i, s))

where cost(i, 0) = 0, cost(i, 1) = |w_i|.

The answer is min(dp[n-1][0], dp[n-1][1]), or -1, if both values turned out to be unattainable (equal to the conditional “infinity”).

Implementation in C++:

    #include <bits/stdc++.h>
    using namespace std;

    const long long INF = 1e18;

    int main() {
        int n;
        cin >> n;

        vector<string> w(n), rw(n); // rw - inverted versions of words
        for (int i = 0; i < n; i++) {
            cin >> w[i];
            rw[i] = w[i];
            reverse(rw[i].begin(), rw[i].end());
        }

        vector<array<long long, 2>> dp(n, {INF, INF});
        dp[0][0] = 0;
        dp[0][1] = (long long)w[0].size();

        for (int i = 1; i < n; i++) {
            for (int s = 0; s < 2; s++) {
                const string& cur = (s == 0) ? w[i] : rw[i];
                long long cost = (s == 0) ? 0 : (long long)w[i].size();

                for (int t = 0; t < 2; t++) {
                    const string& prevWord = (t == 0) ? w[i - 1] : rw[i - 1];
                    if (dp[i - 1][t] < INF && prevWord <= cur) {
                        dp[i][s] = min(dp[i][s], dp[i - 1][t] + cost);
                    }
                }
            }
        }

        long long ans = min(dp[n - 1][0], dp[n - 1][1]);
        cout << (ans >= INF ? -1 : ans) << endl;
        return 0;
    }

Explanations for the structures used: - reverse(rw[i].begin(), rw[i].end()) - function std::reverse from <algorithm> expands the contents of the string "in place" between the iterators begin() (beginning) and end() (end, more precisely, the position immediately after the last element). Used here to prepare a reversed version of each word in advance. - const string& cur = (s == 0) ? w[i] : rw[i]; - The ternary operator condition ? value_if_true : value_if_false selects which of two strings (w[i] or rw[i]) should be referenced by cur, without copying the string (const string& is a reference to the string, not a copy of it, which is faster for long strings). - prevWord <= cur - string comparison by the <= operator in C++ for the std::string type is implemented as a lexicographic comparison (character-by-character, “like in a dictionary”): first, the first characters are compared, if they are equal, the second, and so on; if one string is a prefix of another, the shorter one is considered smaller. This is exactly what we need to check the “non-decreasing” sequence of words. - array<long long, 2> dp(n, {INF, INF}) is a vector of “cost for state 0 / for state 1” pairs, initially filled with “infinities” (unreachable), except for the explicitly calculated base dp[0]. - The double loop for (s...) for (t...) iterates through all 4 combinations (the current state of the word i, the previous state of the word i-1) - since there are only two states for each word, this does not increase the asymptotics, just a constant factor of 4.

Complexity: time - O(n ⋅ L), where L is the average word length (state searches are constant - 4 options per word - but each string comparison prevWord <= cur in the worst case costs O(L)); memory - O(n) for dp, plus O(∑|w_(i)|) for storing the words themselves and their inverted copies.

Check: for the words ["cba", "daced", "decd", "b", "c"] the answer is 3 (you need to reverse the words cba, daced and b for a cost of 3+5+1... however, the exact set of inversions may differ - check on the website with an automatic tester, it is important that the total minimum cost according to the problem conditions is equal 3).

------------------------------------------------------------------------

14. Summary and what to learn next

To briefly summarize the entire lecture in one phrase: find states, find transitions between them, choose the order in which states are calculated - and don’t count the same thing twice. Everything else (top-down or bottom-up, memory saving, answer recovery) is already a toolkit that is built on top of this idea.

Briefly traveled route: - Naive recursion calculates the same subproblems over and over again—hence exponential time. - Memoization (top-down) adds a “notepad” on top of recursion - the same logic, but each subtask is solved once. - Table method (bottom-up) calculates the same thing iteratively, without recursion, usually faster and more call stack safe. - If for the transition you do not need the entire array, but only the last few values, memory can be trimmed to the size of this “window”. - The problem about the grasshopper showed how the transition “along incoming edges” gives a formula of the form f(i) = f(i-1) + f(i-2) + .... - Generalizing the steps to k introduced moving sum - a way to speed up summation over a window. - Replacing the “sum of the number of ways” with “minimum/maximum cost” showed that the structure of the DP does not depend on what exactly you are optimizing. - To restore not only the number, but also the path/plan itself, an additional array of ancestors is used. - The general scheme (states → transitions → traversal order → base → implementation) is applicable to any DP problem, no matter how complex it may seem at first glance.

Where to move next when the basics are learned: 1. Solve the problems from the table in section 12 (0-1 backpack, LIS, LCS, edit distance, etc.) - this is the “basic vocabulary” of the DP, on which almost everything else will then be based. 2. Go to DP by bit masks - there the state is not a number, but a subset encoded by bits. 3. Study interval DP (interval DP), where the state is the segment [l, r] (for example, tasks for splitting a string/array into parts). 4. Next - Tree DP and Digit DP - more specific, but very powerful techniques.

The main advice remains the same: the more tasks you solve with your hands, from start to finish, the faster you will begin to recognize patterns in new conditions. Dynamic programming is primarily a skill in recognizing the structure of a problem, and it can only be learned through practice.
