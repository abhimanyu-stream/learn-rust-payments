# Java → Rust Programs Catalog

## Status: 27 standalone `.rs` programs written — all compile clean with `rustc --edition 2021`

> Each file has a `main()` and can be run with:
> ```
> rustc --edition 2021 basic/01_string_reverse_and_palindrome.rs -o prog.exe && ./prog
> ```

---

## `basic/` — Fundamentals (10 programs)

| File | Java Source | Topics |
|------|------------|--------|
| `01_string_reverse_and_palindrome.rs` | ReverseGivenString, isPalindromeCheck, ReverseWordsByStream, ReverseKeepingSpecialCharsAtItsOwnPlace | String reversal, palindrome, reverse words, reverse keeping specials |
| `02_char_and_word_frequency.rs` | CountCharacterFrequencyHashMap, CountWordFrequencyHashMap, FirstNonRepeatedCharacterInString, FindDuplicateCharsFromStringUsingStreamAPI | HashMap frequency, first non-repeating char, duplicate chars |
| `03_anagram_programs.rs` | AnagramCheck, CheckWhetherTwoWordsAreAnagrams, GroupAnagrams (LC 49) | Anagram check, group anagrams |
| `04_array_operations.rs` | FindSecondLargestNumberInArray, FindMissingNumberInArray, MoveZeros, FindFirstAndLastOccouranceOfElementGivenArray, FindRepeatedElement, FindMostRepeatedValueInArray | 2nd largest, missing number, move zeros, first/last index, most repeated |
| `05_math_programs.rs` | FibonacciSeries, Factorial, FindGivenNumberIsPrimeOrNot, FindPrimeNumbersBetween1ToN, SwapTwoIntegerWithoutThirdVariable, DigitSum, ExcelColumnNumberLogic, ReverseGivenInt | Fibonacci, factorial, primes, digit sum, Excel col, int reverse |
| `06_string_advanced.rs` | RunLengthEncoding, StringPermutations, FindLongestCommonPrefix, IsStringMadeOfCharsInString, SortGivenString, CountAndPrintAllVowelsInStringArrray | RLE, permutations, LCP, substring membership, sort string |
| `07_sorting_and_searching.rs` | BubbleSort, BinarySearch, MergeTwoGivenArrayAfterSortingInNewArray, RotateIntArrayNTimes, AlphabeticalSort | Bubble sort, binary search, merge sorted arrays, array rotation |
| `08_iterator_basics.rs` | CalculateMaxMinSumAverageUsingStream, FindSumOfAllElementsByReduce, StreamFilterStartsWith, UseFilterFindGreaterThan30ToUpperCase, FindLengthOfEachString, RemoveDuplicatesFromListOfStringUsingStreamAPI | Java-8-stream equivalents: map/filter/reduce/collect |
| `09_structs_traits_generics.rs` | AchievingAbstractionInJava, EncapsulationInJava, InheritanceInJava, Shapes, DiamondProblemSolvingApproach, CompareConcept | Encapsulation, abstraction, trait objects, generics, operator overloading, composition |
| `10_string_number_conversions.rs` | CharacterToASCIIOrNumericValue, CardTypeDetector, ValidateCreditCardNumberAndMapProperty, Java17Feature (multiline) | Type conversions, ASCII ops, Luhn check, card type detection |

---

## `intermediate/` — Collections, Design Patterns, Data Structures, LeetCode Medium (10 programs)

| File | Java Source | Topics |
|------|------------|--------|
| `01_collections_and_maps.rs` | HashMapBasics, ConvertListToMap, SortMapObjectByValue, TreeMapWithComparator, HashSetLearning, TreeSetBasic | HashMap/BTreeMap/HashSet/BTreeSet — Java Collections API |
| `02_stream_api_employee_queries.rs` | FindNthHighestSalary, GroupByStreamAPI, FindOddEvenUsingPartitioningBy, Top2HighestPaidEmployeesPerDepartment, ThirdHighestSalariedByAge | Employee stream queries: groupBy, nth salary, top-k per dept |
| `03_design_patterns.rs` | Singleton, BuilderPattern, NotificationStrategyPattern, ObserverPattern, DecoratorPattern, ChainOfResponsibilityPattern | OnceLock singleton, builder, strategy, observer, decorator, chain |
| `04_data_structures.rs` | JavaLinkedList, JavaStack, JavaQueue, JavaBinarySearchTree, InOrderRead/PreOrderRead/PostOrderRead, BFS, DFS, ValidParentheses (LC 20) | Linked list, stack, BST traversals, BFS/DFS, valid parentheses |
| `05_leetcode_array_string.rs` | TwoSumFindIndexesIntArray, PairWithGivenSumInASortedArray, MaxSumOfConsecutiveElements, MaxProductSubarray, StockPriceFindMaxProfit, MoveZeros + LC 15, 42, 56, 128 | LC 1,15,42,53,152,121,56,128 |
| `06_error_handling.rs` | ExceptionHandling, ExceptionpPropagationCheckedExceptionHandling, AvoidNullPointerExceptionByOptional | Result<T,E>, custom errors, ? operator, From trait, Option |
| `07_leetcode_strings_maps.rs` | AnagramCheck + LC 3, 5, 49, 383, 125, 1047, 387, 412 | Sliding window, expand-center palindrome, anagrams, FizzBuzz |
| `08_number_theory_leetcode.rs` | FindGivenNumberIsPrimeOrNot, DigitSum + LC 7, 9, 69, 191, 190, 231, 50 | Reverse int, palindrome number, Luhn, bit ops, fast pow |
| `09_functional_programming.rs` | FunctionAndConsumerAndPredicate, BiFunctionAndBiConsumerAndBiPredicate, CustomFunctionalInterface, AveragePatternSumMapCountMapAvgMap | Fn/FnMut/FnOnce, closures, function composition, stream queries |
| `10_leetcode_two_pointers_sliding.rs` | PairWithGivenSumInASortedArray, MergeTwoArray + LC 11, 167, 26, 27, 209, 438, 567, 88, 905 | Two pointers, sliding window, merge sorted |

---

## `advance/` — Concurrency, Architecture, LeetCode Hard (11 programs)

| File | Java Source | Topics |
|------|------------|--------|
| `01_concurrency_threads.rs` | ExtendsThreadClass, ImplementsRunnableInterface, EvenOddThreadPrinter, PrintABCLockCondition, AtomicIntegerExample, AtomicBooleanExample | Thread spawn, Mutex, Condvar, Atomics, even/odd/ABC printers |
| `02_producer_consumer.rs` | ProducerConsumerArrayBlockingQueue, ProducerConsumerLinkedBlockingQueue, ProducerConsumerLinkedBlockingQueueSemaphore | mpsc channel (unbounded + bounded), manual BoundedQueue with Mutex+Condvar, fan-in |
| `03_lru_cache_lfu_cache.rs` | CachingProxy + LC 146, 460 | LRU Cache, LFU Cache (min-heap) |
| `04_rate_limiter.rs` | BulkheadPatternAndSemaphore + production patterns | Token Bucket, Sliding Window Counter, Leaky Bucket, thread-safe wrapper |
| `05_circuit_breaker.rs` | StepByStepWorkingOfCircuitBreaker, Resilience4jWithSpringBoot | CLOSED→OPEN→HALF_OPEN→CLOSED state machine, Resilience4j equivalent |
| `06_leetcode_advanced.rs` | GroupAnagrams + LC 76, 239, 23, 300, 322, 72 + Topological Sort | Min window substr, sliding max, merge-k-sorted, LIS, coin change, edit distance, Kahn's BFS |
| `07_concurrenthashmap_and_rwlock.rs` | ConcurrentHashMapFailSafe, HashMapConcurrentHashMap, WhyHashMapIsNotThreadSafe | RwLock<HashMap>, 16-shard map, compute/merge patterns |
| `08_event_deduplicator_and_top_k.rs` | EventDeduplicator, TopKFrequentEvents (LC 347), FromListOfStringFindMostRepeatedIP, UserWithMaxTotalTransactionAmountPerDay | Time-window dedup, top-K freq (min-heap), top-K words, IP freq, transaction aggregation |
| `09_thread_pool.rs` | CallableRunnableExecutorService, ExecutorAndExecutorService, CustomThreadPoolNoExecutors, CompletableFutureUsage | Fixed thread pool, Callable via mpsc, CompletableFuture equivalent |
| `10_custom_smart_pointer.rs` | DeepCopyVsShallowCopy, CustomImmutableClass, CloneExample | Rc/RefCell, interior mutability, immutable types, lifetimes, Deref/Drop |
| `11_payment_transaction_system.rs` | PaymentTransaction, BankFindTotalSumByAccountTypeOrCustomerWise, TransactionRollbackCodeReview, ValidateCreditCardNumberAndMapProperty | Payment domain, groupBy, rollback ledger, Luhn validation |

---

## LeetCode Problems Covered

| # | Title | File |
|---|-------|------|
| LC 1   | Two Sum | intermediate/05 |
| LC 2   | (Add Two Numbers — linked list) | intermediate/08 |
| LC 3   | Longest Substring Without Repeating | intermediate/07 |
| LC 5   | Longest Palindromic Substring | intermediate/07 |
| LC 7   | Reverse Integer | intermediate/08 |
| LC 9   | Palindrome Number | intermediate/08 |
| LC 11  | Container With Most Water | intermediate/10 |
| LC 15  | 3Sum | intermediate/05 |
| LC 20  | Valid Parentheses | intermediate/04 |
| LC 23  | Merge K Sorted Lists | advance/06 |
| LC 26  | Remove Duplicates Sorted Array | intermediate/10 |
| LC 27  | Remove Element | intermediate/10 |
| LC 42  | Trapping Rain Water | intermediate/05 |
| LC 49  | Group Anagrams | basic/03, intermediate/07 |
| LC 50  | Pow(x, n) | intermediate/08 |
| LC 53  | Maximum Subarray (Kadane) | intermediate/05 |
| LC 56  | Merge Intervals | intermediate/05 |
| LC 69  | Sqrt(x) | intermediate/08 |
| LC 72  | Edit Distance | advance/06 |
| LC 76  | Minimum Window Substring | advance/06 |
| LC 88  | Merge Sorted Array | intermediate/10 |
| LC 121 | Best Time Buy/Sell Stock | intermediate/05 |
| LC 125 | Valid Palindrome | intermediate/07 |
| LC 128 | Longest Consecutive Sequence | intermediate/05 |
| LC 146 | LRU Cache | advance/03 |
| LC 152 | Max Product Subarray | intermediate/05 |
| LC 167 | Two Sum II | intermediate/10 |
| LC 190 | Reverse Bits | intermediate/08 |
| LC 191 | Number of 1 Bits | intermediate/08 |
| LC 209 | Min Size Subarray Sum | intermediate/10 |
| LC 231 | Power of Two | intermediate/08 |
| LC 239 | Sliding Window Maximum | advance/06 |
| LC 242 | Valid Anagram | intermediate/07 |
| LC 283 | Move Zeros | basic/04, intermediate/05 |
| LC 300 | Longest Increasing Subsequence | advance/06 |
| LC 322 | Coin Change | advance/06 |
| LC 347 | Top K Frequent Elements | advance/08 |
| LC 383 | Ransom Note | intermediate/07 |
| LC 387 | First Unique Character | intermediate/07 |
| LC 412 | FizzBuzz | intermediate/07 |
| LC 438 | Find All Anagrams | intermediate/10 |
| LC 460 | LFU Cache | advance/03 |
| LC 567 | Permutation in String | intermediate/10 |
| LC 692 | Top K Frequent Words | advance/08 |
| LC 905 | Sort Array By Parity | intermediate/10 |

**Total: 27 Rust programs | 46 LeetCode problems | 100+ Java catalog items covered**
