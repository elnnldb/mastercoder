package lab04

import mastercoder.Assert

/**
 * Lab04-01-ViewModelUseCase
 *
 * WHY: ViewModels call use cases; repositories stay swappable.
 * WORKED EXAMPLE: load() fills uiState from fake repo
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab04_01_ViewModelUseCase {

    interface UserRepo { fun names(): List<String> }
    class GetUsers(private val repo: UserRepo) {
        operator fun invoke(): List<String> = repo.names().sorted()
    }
    class UsersViewModel(private val getUsers: GetUsers) {
        var uiState: List<String> = emptyList()
            private set
        fun load() { uiState = getUsers() }
    }
    class FakeUserRepo(private val data: List<String>) : UserRepo {
        override fun names(): List<String> = data
    }


    @JvmStatic
    fun main(args: Array<String>) {

        val vm = UsersViewModel(GetUsers(FakeUserRepo(listOf("b", "a"))))
        vm.load()
        Assert.eq(listOf("a", "b"), vm.uiState)

        Assert.ok("lab04_01_viewmodelusecase")
    }
}
