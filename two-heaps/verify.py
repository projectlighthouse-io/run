import statistics
def swm(nums,k):
    return [statistics.median(nums[i:i+k]) for i in range(len(nums)-k+1)]
print(swm([1,2,-1,3,5],2))
print(swm([1,3,-1,-3,5,3,6,7],3))
print(swm([1,2,3,4,5,6],4))
